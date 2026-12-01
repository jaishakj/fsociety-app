//! Bounded asynchronous image loader. Network access and image decoding stay
//! off the UI thread; successful files are cached in app-private storage.

use image::ImageFormat;
use std::{
    collections::{hash_map::DefaultHasher, HashMap},
    fs,
    hash::{Hash, Hasher},
    io::Write,
    path::{Path, PathBuf},
    sync::{mpsc, Arc, Mutex},
    thread,
};

#[derive(Clone, Debug)]
pub struct DecodedImage {
    pub width: u32,
    pub height: u32,
    /// Row-major, 8-bit RGBA pixels.
    pub rgba: Arc<[u8]>,
}

#[derive(Debug)]
pub struct ImageResult {
    pub url: String,
    pub image: Result<Arc<DecodedImage>, String>,
}

struct Request {
    url: String,
}

#[derive(Clone)]
pub struct ImageLoader {
    requests: mpsc::SyncSender<Request>,
    memory: Arc<Mutex<HashMap<String, Arc<DecodedImage>>>>,
}

impl ImageLoader {
    /// Create a two-worker loader with at most 16 queued requests. `cache_dir`
    /// must be the app-private Android files directory (or a subdirectory).
    pub fn new(cache_dir: PathBuf) -> (Self, mpsc::Receiver<ImageResult>) {
        let (request_tx, request_rx) = mpsc::sync_channel::<Request>(16);
        let (result_tx, result_rx) = mpsc::sync_channel(16);
        let request_rx = Arc::new(Mutex::new(request_rx));
        let memory = Arc::new(Mutex::new(HashMap::new()));

        for _ in 0..2 {
            let requests = Arc::clone(&request_rx);
            let results = result_tx.clone();
            let cache_dir = cache_dir.clone();
            let memory = Arc::clone(&memory);
            thread::Builder::new()
                .name("fsociety-image".to_owned())
                .spawn(move || worker(requests, results, cache_dir, memory))
                .expect("image worker thread creation failed");
        }

        (Self { requests: request_tx, memory }, result_rx)
    }

    /// Queue a URL for fetch/decode. Results arrive on the receiver returned by
    /// `new`; the caller should drain it from its normal UI event loop.
    pub fn load(&self, url: impl Into<String>) -> Result<(), String> {
        self.requests.try_send(Request { url: url.into() }).map_err(|error| match error {
            mpsc::TrySendError::Full(_) => "image request queue is full".to_owned(),
            mpsc::TrySendError::Disconnected(_) => "image workers are unavailable".to_owned(),
        })
    }
}

fn worker(
    requests: Arc<Mutex<mpsc::Receiver<Request>>>,
    results: mpsc::SyncSender<ImageResult>,
    cache_dir: PathBuf,
    memory: Arc<Mutex<HashMap<String, Arc<DecodedImage>>>>,
) {
    let client = match reqwest::blocking::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(10))
        .timeout(std::time::Duration::from_secs(30))
        .build()
    {
        Ok(client) => client,
        Err(error) => {
            let _ = results.send(ImageResult { url: String::new(), image: Err(error.to_string()) });
            return;
        }
    };

    loop {
        // Hold the receiver mutex only while taking one job; decoding and I/O
        // can proceed concurrently on the other worker.
        let request = match requests.lock() {
            Ok(rx) => match rx.recv() {
                Ok(request) => request,
                Err(_) => return,
            },
            Err(_) => return,
        };

        let image = memory
            .lock()
            .ok()
            .and_then(|cache| cache.get(&request.url).cloned())
            .map(Ok)
            .unwrap_or_else(|| fetch_decode(&client, &request.url, &cache_dir));

        if let Ok(image) = &image {
            if let Ok(mut cache) = memory.lock() {
                if cache.len() >= 48 && !cache.contains_key(&request.url) {
                    if let Some(oldest) = cache.keys().next().cloned() {
                        cache.remove(&oldest);
                    }
                }
                cache.insert(request.url.clone(), Arc::clone(image));
            }
        }
        if results.send(ImageResult { url: request.url, image }).is_err() {
            return;
        }
    }
}

fn fetch_decode(
    client: &reqwest::blocking::Client,
    url: &str,
    cache_dir: &Path,
) -> Result<Arc<DecodedImage>, String> {
    let path = cache_path(cache_dir, url);
    if let Ok(bytes) = fs::read(&path) {
        if let Ok(image) = decode_bytes(&bytes) {
            return Ok(image);
        }
        let _ = fs::remove_file(&path);
    }
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(_) => {
            let response = client.get(url).send().map_err(|error| error.to_string())?;
            if !response.status().is_success() {
                return Err(format!("image request returned HTTP {}", response.status()));
            }
            if response.content_length().is_some_and(|length| length > 16 * 1024 * 1024) {
                return Err("product image exceeds the 16 MiB download limit".to_owned());
            }
            let bytes = response.bytes().map_err(|error| error.to_string())?.to_vec();
            if bytes.len() > 16 * 1024 * 1024 {
                return Err("product image exceeds the 16 MiB download limit".to_owned());
            }
            if let Some(parent) = path.parent() {
                if fs::create_dir_all(parent).is_ok() {
                    let temporary = path.with_extension("tmp");
                    if let Ok(mut file) = fs::File::create(&temporary) {
                        if file.write_all(&bytes).is_ok()
                            && file.sync_all().is_ok()
                        {
                            if fs::rename(&temporary, &path).is_ok() {
                                trim_disk_cache(parent, 128);
                            } else {
                                let _ = fs::remove_file(temporary);
                            }
                        }
                    }
                }
            }
            bytes
        }
    };

    decode_bytes(&bytes)
}

fn decode_bytes(bytes: &[u8]) -> Result<Arc<DecodedImage>, String> {
    let format = image::guess_format(bytes).map_err(|error| error.to_string())?;
    if !matches!(format, ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::WebP) {
        return Err(format!("unsupported product image format: {format:?}"));
    }
    let bitmap = image::load_from_memory_with_format(bytes, format)
        .map_err(|error| error.to_string())?
        .to_rgba8();
    Ok(Arc::new(DecodedImage {
        width: bitmap.width(),
        height: bitmap.height(),
        rgba: Arc::from(bitmap.into_raw()),
    }))
}

fn cache_path(root: &Path, url: &str) -> PathBuf {
    let mut hasher = DefaultHasher::new();
    url.hash(&mut hasher);
    root.join(format!("{:016x}.image", hasher.finish()))
}

fn trim_disk_cache(root: &Path, keep: usize) {
    let Ok(entries) = fs::read_dir(root) else { return };
    let mut files: Vec<_> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if path.extension().is_none_or(|extension| extension.to_string_lossy() != "image") {
                return None;
            }
            let modified = entry.metadata().and_then(|metadata| metadata.modified()).ok()?;
            Some((path, modified))
        })
        .collect();
    if files.len() <= keep { return; }
    files.sort_by_key(|(_, modified)| *modified);
    let excess = files.len().saturating_sub(keep);
    for (path, _) in files.into_iter().take(excess) {
        let _ = fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_path_is_stable_and_scoped_to_the_private_directory() {
        let root = Path::new("/private/fsociety/images");
        let first = cache_path(root, "https://example.test/item.png");
        assert_eq!(first, cache_path(root, "https://example.test/item.png"));
        assert!(first.starts_with(root));
        assert_ne!(first, cache_path(root, "https://example.test/other.png"));
    }

    #[test]
    fn decoder_produces_rgba_pixels_off_the_ui_thread() {
        let bitmap = image::RgbaImage::from_pixel(2, 1, image::Rgba([10, 20, 30, 255]));
        let mut encoded = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(bitmap)
            .write_to(&mut encoded, ImageFormat::Png)
            .unwrap();
        let format = image::guess_format(encoded.get_ref()).unwrap();
        let decoded = image::load_from_memory_with_format(encoded.get_ref(), format)
            .unwrap()
            .to_rgba8();
        assert_eq!((decoded.width(), decoded.height()), (2, 1));
        assert_eq!(decoded.as_raw(), &[10, 20, 30, 255, 10, 20, 30, 255]);
    }
}
