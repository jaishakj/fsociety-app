//! Bounded asynchronous image fetcher with a small LRU memory cache and a
//! capped app-private disk cache. Makepad decodes the returned bytes off the UI
//! thread and can size the decode to the image widget's measured bounds.

use makepad_widgets::makepad_platform::thread::SignalToUI;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
    io::{Read, Write},
    net::{IpAddr, Ipv4Addr},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc, Arc, Condvar, Mutex,
    },
    thread,
    time::Duration,
};

const WORKER_COUNT: usize = 4;
pub(crate) const MEMORY_CACHE_BUDGET: usize = 24 * 1024 * 1024;
const DISK_CACHE_BUDGET: u64 = 128 * 1024 * 1024;
const DISK_TRIM_INTERVAL: u64 = 16;
const MAX_IMAGE_BYTES: u64 = 8 * 1024 * 1024;
static DISK_WRITES: AtomicU64 = AtomicU64::new(0);
pub const DISK_CACHE_LIMIT_BYTES: u64 = DISK_CACHE_BUDGET;
/// Target decode bounds for product imagery (applied via Makepad `downscale_to_drawn_size`).
#[allow(dead_code)]
pub const TARGET_GRID_PX: u32 = 540;
#[allow(dead_code)]
pub const TARGET_PDP_PX: u32 = 1080;

#[derive(Clone, Copy, Debug, Default)]
pub struct ImageStats {
    pub mem_hits: u64,
    pub disk_hits: u64,
    #[allow(dead_code)]
    pub network_fetches: u64,
    pub misses: u64,
    pub cancelled: u64,
    pub queue_depth: usize,
    pub mem_used_bytes: usize,
}

#[derive(Default)]
struct ImageCounters {
    mem_hits: AtomicU64,
    disk_hits: AtomicU64,
    network_fetches: AtomicU64,
    misses: AtomicU64,
    cancelled: AtomicU64,
}

#[derive(Debug)]
pub struct ImageResult {
    pub url: String,
    pub bytes: Result<Arc<[u8]>, String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImagePriority {
    Visible,
    Prefetch,
}

#[derive(Default)]
struct PriorityQueue {
    visible: VecDeque<String>,
    prefetch: VecDeque<String>,
    closed: bool,
}

impl PriorityQueue {
    fn push(&mut self, url: String, priority: ImagePriority) {
        match priority {
            ImagePriority::Visible => {
                if self.visible.iter().any(|existing| existing == &url) {
                    return;
                }
                self.prefetch.retain(|existing| existing != &url);
                self.visible.push_back(url);
            }
            ImagePriority::Prefetch => {
                if self.visible.iter().any(|existing| existing == &url)
                    || self.prefetch.iter().any(|existing| existing == &url)
                {
                    return;
                }
                self.prefetch.push_back(url);
            }
        }
    }

    fn pop(&mut self) -> Option<String> {
        self.visible
            .pop_front()
            .or_else(|| self.prefetch.pop_front())
    }

    fn len(&self) -> usize {
        self.visible.len() + self.prefetch.len()
    }

    fn clear_prefetch(&mut self) -> Vec<String> {
        self.prefetch.drain(..).collect()
    }

    fn cancel_except(&mut self, keep: &HashSet<String>) -> Vec<String> {
        let mut dropped = Vec::new();
        let mut kept_visible = VecDeque::with_capacity(self.visible.len());
        for url in self.visible.drain(..) {
            if keep.contains(&url) {
                kept_visible.push_back(url);
            } else {
                dropped.push(url);
            }
        }
        self.visible = kept_visible;
        let mut kept_prefetch = VecDeque::with_capacity(self.prefetch.len());
        for url in self.prefetch.drain(..) {
            if keep.contains(&url) {
                kept_prefetch.push_back(url);
            } else {
                dropped.push(url);
            }
        }
        self.prefetch = kept_prefetch;
        dropped
    }
}

struct MemoryEntry {
    bytes: Arc<[u8]>,
    last_used: u64,
}

struct MemoryCache {
    entries: HashMap<String, MemoryEntry>,
    used_bytes: usize,
    budget_bytes: usize,
    clock: u64,
}

impl MemoryCache {
    fn new(budget_bytes: usize) -> Self {
        Self {
            entries: HashMap::new(),
            used_bytes: 0,
            budget_bytes,
            clock: 0,
        }
    }

    fn get(&mut self, key: &str) -> Option<Arc<[u8]>> {
        self.clock = self.clock.wrapping_add(1);
        let entry = self.entries.get_mut(key)?;
        entry.last_used = self.clock;
        Some(Arc::clone(&entry.bytes))
    }

    fn insert(&mut self, key: String, bytes: Arc<[u8]>) {
        let size = bytes.len();
        if size > self.budget_bytes {
            return;
        }
        if let Some(removed) = self.entries.remove(&key) {
            self.used_bytes = self.used_bytes.saturating_sub(removed.bytes.len());
        }
        self.clock = self.clock.wrapping_add(1);
        self.used_bytes = self.used_bytes.saturating_add(size);
        self.entries.insert(
            key,
            MemoryEntry {
                bytes,
                last_used: self.clock,
            },
        );
        while self.used_bytes > self.budget_bytes {
            let Some(oldest) = self
                .entries
                .iter()
                .min_by_key(|(_, entry)| entry.last_used)
                .map(|(key, _)| key.clone())
            else {
                break;
            };
            if let Some(removed) = self.entries.remove(&oldest) {
                self.used_bytes = self.used_bytes.saturating_sub(removed.bytes.len());
            }
        }
    }

    fn trim_to(&mut self, target_bytes: usize) {
        while self.used_bytes > target_bytes {
            let Some(oldest) = self
                .entries
                .iter()
                .min_by_key(|(_, entry)| entry.last_used)
                .map(|(key, _)| key.clone())
            else {
                break;
            };
            if let Some(removed) = self.entries.remove(&oldest) {
                self.used_bytes = self.used_bytes.saturating_sub(removed.bytes.len());
            }
        }
    }

    fn clear(&mut self) {
        self.entries.clear();
        self.used_bytes = 0;
    }
}

#[derive(Default)]
struct SharedState {
    memory: Option<MemoryCache>,
    in_flight: HashSet<String>,
}

#[derive(Clone)]
pub struct ImageLoader {
    queue: Arc<(Mutex<PriorityQueue>, Condvar)>,
    state: Arc<Mutex<SharedState>>,
    counters: Arc<ImageCounters>,
    results: mpsc::Sender<ImageResult>,
    cache_dir: PathBuf,
}

impl ImageLoader {
    /// Create up to four background fetch workers draining visible URLs before prefetch URLs.
    /// `cache_dir` must point into the app's private cache directory.
    /// Never panics if the OS refuses to spawn a worker thread under memory pressure.
    pub fn new(cache_dir: PathBuf) -> (Self, mpsc::Receiver<ImageResult>) {
        let (result_tx, result_rx) = mpsc::channel();
        let state = Arc::new(Mutex::new(SharedState {
            memory: Some(MemoryCache::new(MEMORY_CACHE_BUDGET)),
            in_flight: HashSet::new(),
        }));
        let counters = Arc::new(ImageCounters::default());
        let queue = Arc::new((Mutex::new(PriorityQueue::default()), Condvar::new()));
        let mut spawned = 0usize;
        for worker_index in 0..WORKER_COUNT {
            let queue = Arc::clone(&queue);
            let results = result_tx.clone();
            let worker_cache_dir = cache_dir.clone();
            let state = Arc::clone(&state);
            let counters = Arc::clone(&counters);
            if thread::Builder::new()
                .name(format!("fsociety-image-{worker_index}"))
                .spawn(move || worker(queue, results, worker_cache_dir, state, counters))
                .is_ok()
            {
                spawned += 1;
            }
        }
        if spawned == 0 {
            if let Ok(mut q) = queue.0.lock() {
                q.closed = true;
            }
        }
        (
            Self {
                queue,
                state,
                counters,
                results: result_tx,
                cache_dir,
            },
            result_rx,
        )
    }

    /// Snapshot current queue depth, cache hits/misses, cancellations, and RAM usage.
    pub fn stats(&self) -> ImageStats {
        let queue_depth = self.queue.0.lock().map(|q| q.len()).unwrap_or(0);
        let mem_used_bytes = self
            .state
            .lock()
            .ok()
            .and_then(|s| s.memory.as_ref().map(|m| m.used_bytes))
            .unwrap_or(0);
        ImageStats {
            mem_hits: self.counters.mem_hits.load(Ordering::Relaxed),
            disk_hits: self.counters.disk_hits.load(Ordering::Relaxed),
            network_fetches: self.counters.network_fetches.load(Ordering::Relaxed),
            misses: self.counters.misses.load(Ordering::Relaxed),
            cancelled: self.counters.cancelled.load(Ordering::Relaxed),
            queue_depth,
            mem_used_bytes,
        }
    }

    /// Returns true if no image worker thread could be spawned (low-memory pressure).
    pub fn is_degraded(&self) -> bool {
        self.queue.0.lock().map(|q| q.closed).unwrap_or(true)
    }

    /// Release in-memory image bytes and queued prefetches under memory pressure.
    /// The private disk cache remains intact for fast re-reads.
    #[allow(dead_code)]
    pub fn trim_memory(&self) {
        self.clear_prefetch();
        if let Ok(mut state) = self.state.lock() {
            if let Some(cache) = state.memory.as_mut() {
                cache.clear();
            }
        }
    }

    /// Soft-evict LRU entries down to half the RAM budget on route switches in
    /// low-memory mode so hot visible thumbnails stay cached without popping.
    pub fn trim_to_half(&self) {
        self.clear_prefetch();
        if let Ok(mut state) = self.state.lock() {
            if let Some(cache) = state.memory.as_mut() {
                cache.trim_to(MEMORY_CACHE_BUDGET / 2);
            }
        }
    }

    /// Cancel queued offscreen URLs not present in `keep` so workers focus on the viewport.
    pub fn cancel_offscreen_except(&self, keep: &HashSet<String>) {
        let dropped = {
            let (lock, _) = &*self.queue;
            let Ok(mut q) = lock.lock() else {
                return;
            };
            q.cancel_except(keep)
        };
        if !dropped.is_empty() {
            self.counters
                .cancelled
                .fetch_add(dropped.len() as u64, Ordering::Relaxed);
            if let Ok(mut state) = self.state.lock() {
                for url in dropped {
                    state.in_flight.remove(&url);
                }
            }
        }
    }

    /// Drop queued prefetch requests when leaving a route so the new screen's
    /// visible images decode first.
    pub fn clear_prefetch(&self) {
        let dropped = {
            let (lock, _) = &*self.queue;
            let Ok(mut q) = lock.lock() else {
                return;
            };
            q.clear_prefetch()
        };
        if !dropped.is_empty() {
            self.counters
                .cancelled
                .fetch_add(dropped.len() as u64, Ordering::Relaxed);
            if let Ok(mut state) = self.state.lock() {
                for url in dropped {
                    state.in_flight.remove(&url);
                }
            }
        }
    }

    pub fn cache_stats(&self) -> (usize, u64) {
        let Ok(entries) = fs::read_dir(&self.cache_dir) else {
            return (0, 0);
        };
        let mut count = 0usize;
        let mut bytes = 0u64;
        for entry in entries.flatten() {
            let path = entry.path();
            if path
                .extension()
                .is_some_and(|extension| extension == "image")
            {
                if let Ok(meta) = entry.metadata() {
                    count = count.saturating_add(1);
                    bytes = bytes.saturating_add(meta.len());
                }
            }
        }
        (count, bytes)
    }

    pub fn clear_cache(&self) -> (usize, u64) {
        if let Ok(mut state) = self.state.lock() {
            if let Some(cache) = state.memory.as_mut() {
                cache.clear();
            }
        }
        let Ok(entries) = fs::read_dir(&self.cache_dir) else {
            return (0, 0);
        };
        let mut removed = 0usize;
        let mut freed = 0u64;
        for entry in entries.flatten() {
            let path = entry.path();
            if path
                .extension()
                .is_some_and(|extension| extension == "image")
            {
                let size = entry.metadata().map_or(0, |meta| meta.len());
                if fs::remove_file(path).is_ok() {
                    removed = removed.saturating_add(1);
                    freed = freed.saturating_add(size);
                }
            }
        }
        (removed, freed)
    }

    /// Return a synchronous memory-cache hit without queuing a worker fetch
    /// or signaling the UI thread again.
    pub fn cached_bytes(&self, url: &str) -> Option<Arc<[u8]>> {
        parse_image_url(url).ok()?;
        let mut state = self.state.lock().ok()?;
        let hit = state.memory.as_mut()?.get(url);
        if hit.is_some() {
            self.counters.mem_hits.fetch_add(1, Ordering::Relaxed);
        }
        hit
    }

    /// Queue a URL once with explicit priority (`Visible` always preempts `Prefetch`).
    /// Re-requesting an already-queued `Prefetch` URL as `Visible` promotes it.
    pub fn load_with_priority(
        &self,
        url: impl Into<String>,
        priority: ImagePriority,
    ) -> Result<(), String> {
        let url = url.into();
        parse_image_url(&url)?;
        let (cached, already_in_flight) = {
            let mut state = self
                .state
                .lock()
                .map_err(|_| "image cache is unavailable".to_owned())?;
            if let Some(bytes) = state.memory.as_mut().and_then(|cache| cache.get(&url)) {
                self.counters.mem_hits.fetch_add(1, Ordering::Relaxed);
                (Some(bytes), false)
            } else if !state.in_flight.insert(url.clone()) {
                (None, true)
            } else {
                self.counters.misses.fetch_add(1, Ordering::Relaxed);
                (None, false)
            }
        };
        if let Some(bytes) = cached {
            self.publish(ImageResult {
                url,
                bytes: Ok(bytes),
            })?;
            return Ok(());
        }
        if already_in_flight {
            if priority == ImagePriority::Visible {
                let (lock, _) = &*self.queue;
                if let Ok(mut q) = lock.lock() {
                    if q.prefetch.iter().any(|existing| existing == &url) {
                        q.push(url, ImagePriority::Visible);
                    }
                }
            }
            return Ok(());
        }

        let (lock, cv) = &*self.queue;
        let mut q = lock
            .lock()
            .map_err(|_| "image workers are unavailable".to_owned())?;
        if q.closed {
            if let Ok(mut state) = self.state.lock() {
                state.in_flight.remove(&url);
            }
            return Err("image workers are unavailable".to_owned());
        }
        q.push(url, priority);
        cv.notify_one();
        Ok(())
    }

    /// Queue a URL once even when several cards request the same image. Cached
    /// bytes are returned immediately through the result receiver.
    pub fn load(&self, url: impl Into<String>) -> Result<(), String> {
        self.load_with_priority(url, ImagePriority::Visible)
    }

    fn publish(&self, result: ImageResult) -> Result<(), String> {
        self.results
            .send(result)
            .map_err(|_| "image event receiver is unavailable".to_owned())?;
        SignalToUI::set_ui_signal();
        Ok(())
    }
}

fn worker(
    queue: Arc<(Mutex<PriorityQueue>, Condvar)>,
    results: mpsc::Sender<ImageResult>,
    cache_dir: PathBuf,
    state: Arc<Mutex<SharedState>>,
    counters: Arc<ImageCounters>,
) {
    let client = reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(4))
        .timeout(Duration::from_secs(8))
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.previous().len() < 3 && validate_image_url(attempt.url()).is_ok() {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .build()
        .map_err(|error| error.to_string());

    loop {
        let url = {
            let (lock, cv) = &*queue;
            let Ok(mut q) = lock.lock() else {
                return;
            };
            loop {
                if let Some(next_url) = q.pop() {
                    break next_url;
                }
                if q.closed {
                    return;
                }
                match cv.wait(q) {
                    Ok(guard) => q = guard,
                    Err(_) => return,
                }
            }
        };
        let result = match &client {
            Ok(client) => fetch_bytes(client, &url, &cache_dir, &counters),
            Err(error) => Err(error.clone()),
        };
        if let Ok(bytes) = &result {
            if let Ok(mut state) = state.lock() {
                if let Some(cache) = state.memory.as_mut() {
                    cache.insert(url.clone(), Arc::clone(bytes));
                }
            }
        }
        if let Ok(mut state) = state.lock() {
            state.in_flight.remove(&url);
        }
        if results.send(ImageResult { url, bytes: result }).is_err() {
            return;
        }
        SignalToUI::set_ui_signal();
    }
}

fn fetch_bytes(
    client: &reqwest::blocking::Client,
    url: &str,
    cache_dir: &Path,
    counters: &ImageCounters,
) -> Result<Arc<[u8]>, String> {
    parse_image_url(url)?;
    let path = cache_path(cache_dir, url);
    if let Ok(metadata) = fs::metadata(&path) {
        if metadata.len() > 0 && metadata.len() <= MAX_IMAGE_BYTES {
            if let Ok(bytes) = fs::read(&path) {
                if !bytes.is_empty() {
                    counters.disk_hits.fetch_add(1, Ordering::Relaxed);
                    return Ok(Arc::from(bytes));
                }
            }
        }
        let _ = fs::remove_file(&path);
    }

    counters.network_fetches.fetch_add(1, Ordering::Relaxed);

    let response = client
        .get(url)
        .send()
        .map_err(|error| format!("image request failed: {error}"))?;
    if !response.status().is_success() {
        return Err(format!("image server returned HTTP {}", response.status()));
    }
    validate_image_url(response.url())?;
    if response
        .content_length()
        .is_some_and(|length| length > MAX_IMAGE_BYTES)
    {
        return Err("product image exceeds the 8 MiB download limit".to_owned());
    }
    let (bytes, exceeded) = read_image_bounded(response)?;
    if exceeded {
        return Err("product image exceeds the 8 MiB download limit".to_owned());
    }
    if bytes.is_empty() {
        return Err("product image payload was empty".to_owned());
    }
    let bytes: Arc<[u8]> = Arc::from(bytes);
    if let Some(parent) = path.parent() {
        if fs::create_dir_all(parent).is_ok() {
            let temporary = path.with_extension("tmp");
            if let Ok(mut file) = fs::File::create(&temporary) {
                if file.write_all(&bytes).is_ok()
                    && file.sync_all().is_ok()
                    && fs::rename(&temporary, &path).is_ok()
                {
                    if DISK_WRITES
                        .fetch_add(1, Ordering::Relaxed)
                        .is_multiple_of(DISK_TRIM_INTERVAL)
                    {
                        trim_disk_cache(parent, DISK_CACHE_BUDGET);
                    }
                } else {
                    let _ = fs::remove_file(temporary);
                }
            }
        }
    }
    Ok(bytes)
}

fn parse_image_url(value: &str) -> Result<reqwest::Url, String> {
    let url = reqwest::Url::parse(value).map_err(|_| "product image URL is invalid".to_owned())?;
    validate_image_url(&url)?;
    Ok(url)
}

fn validate_image_url(url: &reqwest::Url) -> Result<(), String> {
    let host = url
        .host_str()
        .ok_or_else(|| "product image URL has no host".to_owned())?;
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || host.eq_ignore_ascii_case("localhost")
        || host.to_ascii_lowercase().ends_with(".localhost")
        || host.to_ascii_lowercase().ends_with(".local")
        || host.to_ascii_lowercase().ends_with(".internal")
    {
        return Err("product image URL must use a public HTTPS host".to_owned());
    }
    let normalized_host = host
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .unwrap_or(host);
    if let Ok(address) = normalized_host.parse::<IpAddr>() {
        let is_public = match address {
            IpAddr::V4(address) => is_public_ipv4(address),
            IpAddr::V6(address) => {
                !address.is_loopback()
                    && !address.is_unique_local()
                    && !address.is_unicast_link_local()
                    && !address.is_unspecified()
                    && !address.is_multicast()
                    && address.to_ipv4_mapped().is_none_or(is_public_ipv4)
            }
        };
        if !is_public {
            return Err("product image URL must use a public HTTPS host".to_owned());
        }
    }
    Ok(())
}

fn is_public_ipv4(address: Ipv4Addr) -> bool {
    !address.is_private()
        && !address.is_loopback()
        && !address.is_link_local()
        && !address.is_unspecified()
        && !address.is_multicast()
        && !address.is_broadcast()
}

fn read_image_bounded(reader: impl Read) -> Result<(Vec<u8>, bool), String> {
    let mut bytes = Vec::with_capacity(MAX_IMAGE_BYTES.min(512 * 1024) as usize);
    reader
        .take(MAX_IMAGE_BYTES.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|_| "image download could not finish".to_owned())?;
    let exceeded = bytes.len() as u64 > MAX_IMAGE_BYTES;
    bytes.truncate(MAX_IMAGE_BYTES as usize);
    Ok((bytes, exceeded))
}

fn cache_path(root: &Path, url: &str) -> PathBuf {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in url.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    root.join(format!("{hash:016x}.image"))
}

fn trim_disk_cache(root: &Path, budget_bytes: u64) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    let mut files: Vec<_> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if path
                .extension()
                .is_none_or(|extension| extension.to_string_lossy() != "image")
            {
                return None;
            }
            let metadata = entry.metadata().ok()?;
            Some((path, metadata.modified().ok()?, metadata.len()))
        })
        .collect();
    let mut total_bytes: u64 = files.iter().map(|(_, _, size)| *size).sum();
    if total_bytes <= budget_bytes {
        return;
    }
    files.sort_by_key(|(_, modified, _)| *modified);
    for (path, _, size) in files {
        if total_bytes <= budget_bytes {
            break;
        }
        if fs::remove_file(path).is_ok() {
            total_bytes = total_bytes.saturating_sub(size);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{cache_path, parse_image_url, read_image_bounded, MemoryCache};
    use std::sync::Arc;
    use std::{io::Cursor, path::Path};

    #[test]
    fn cache_path_is_stable_and_scoped_to_the_private_directory() {
        let root = Path::new("/private/fsociety/images");
        let first = cache_path(root, "https://example.test/item.png");
        assert_eq!(first, cache_path(root, "https://example.test/item.png"));
        assert!(first.starts_with(root));
        assert_ne!(first, cache_path(root, "https://example.test/other.png"));
    }

    #[test]
    fn memory_cache_evicts_least_recently_used_bytes_at_its_budget() {
        let mut cache = MemoryCache::new(8);
        cache.insert("a".to_owned(), Arc::from([1, 2, 3, 4]));
        cache.insert("b".to_owned(), Arc::from([5, 6, 7, 8]));
        assert!(cache.get("a").is_some());
        cache.insert("c".to_owned(), Arc::from([9, 10, 11, 12]));

        assert!(cache.get("a").is_some());
        assert!(cache.get("b").is_none());
        assert!(cache.get("c").is_some());
        assert!(cache.used_bytes <= cache.budget_bytes);
    }

    #[test]
    fn a_single_image_larger_than_the_memory_budget_is_not_cached() {
        let mut cache = MemoryCache::new(3);
        cache.insert("large".to_owned(), Arc::from([1, 2, 3, 4]));

        assert!(cache.get("large").is_none());
        assert_eq!(cache.used_bytes, 0);
    }

    #[test]
    fn image_loader_rejects_cleartext_and_private_hosts() {
        for value in [
            "http://images.example.test/item.png",
            "https://localhost/item.png",
            "https://127.0.0.1/item.png",
            "https://[::1]/item.png",
            "https://[fe80::1]/item.png",
            "https://[::ffff:127.0.0.1]/item.png",
            "https://[::ffff:10.0.0.1]/item.png",
            "https://user:password@images.example.test/item.png",
        ] {
            assert!(parse_image_url(value).is_err(), "accepted {value}");
        }
    }

    #[test]
    fn image_payload_limit_is_enforced_while_streaming() {
        let payload = vec![0_u8; super::MAX_IMAGE_BYTES as usize + 1];
        let (bytes, exceeded) = read_image_bounded(Cursor::new(payload)).unwrap();
        assert!(exceeded);
        assert_eq!(bytes.len() as u64, super::MAX_IMAGE_BYTES);
    }

    #[test]
    fn cached_bytes_returns_memory_hit_without_receiving_queue() {
        let dir = std::env::temp_dir().join("fsociety-image-fastpath-test");
        let (loader, rx) = super::ImageLoader::new(dir);
        let url = "https://images.example.test/fastpath.png";
        {
            let mut state = loader.state.lock().unwrap();
            state
                .memory
                .as_mut()
                .unwrap()
                .insert(url.to_owned(), Arc::from([10_u8, 20, 30]));
        }
        let hit = loader.cached_bytes(url).expect("memory cache hit expected");
        assert_eq!(&*hit, &[10_u8, 20, 30]);
        assert!(rx.try_recv().is_err());
        assert!(loader
            .cached_bytes("http://images.example.test/bad.png")
            .is_none());
    }

    #[test]
    fn priority_queue_drains_visible_before_prefetch_and_clears_prefetch() {
        let mut q = super::PriorityQueue::default();
        q.push("https://a.test/1".into(), super::ImagePriority::Prefetch);
        q.push("https://a.test/2".into(), super::ImagePriority::Visible);
        q.push("https://a.test/3".into(), super::ImagePriority::Prefetch);
        // Promoting an existing prefetch URL moves it into visible without duplicating.
        q.push("https://a.test/3".into(), super::ImagePriority::Visible);
        assert_eq!(q.len(), 3);
        assert_eq!(q.pop().as_deref(), Some("https://a.test/2"));
        assert_eq!(q.pop().as_deref(), Some("https://a.test/3"));
        let dropped = q.clear_prefetch();
        assert_eq!(dropped.len(), 1);
        assert!(q.pop().is_none());
    }

    #[test]
    fn priority_queue_cancels_offscreen_urls_not_in_keep_set() {
        let mut q = super::PriorityQueue::default();
        q.push("https://a.test/keep".into(), super::ImagePriority::Visible);
        q.push("https://a.test/drop1".into(), super::ImagePriority::Visible);
        q.push(
            "https://a.test/drop2".into(),
            super::ImagePriority::Prefetch,
        );
        let keep = std::collections::HashSet::from(["https://a.test/keep".to_owned()]);
        let dropped = q.cancel_except(&keep);
        assert_eq!(dropped.len(), 2);
        assert_eq!(q.pop().as_deref(), Some("https://a.test/keep"));
        assert!(q.pop().is_none());
    }

    #[test]
    fn trim_memory_clears_memory_cache_and_prefetches() {
        let dir = std::env::temp_dir().join("fsociety-image-trim-test");
        let (loader, _rx) = super::ImageLoader::new(dir);
        let url = "https://images.example.test/trim.png";
        {
            let mut state = loader.state.lock().unwrap();
            state
                .memory
                .as_mut()
                .unwrap()
                .insert(url.to_owned(), Arc::from([1_u8, 2, 3, 4]));
        }
        let _ = loader.load_with_priority(
            "https://images.example.test/prefetch.png",
            super::ImagePriority::Prefetch,
        );
        assert!(loader.cached_bytes(url).is_some());
        loader.trim_memory();
        assert!(loader.cached_bytes(url).is_none());
    }
}
