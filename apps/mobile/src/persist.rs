//! Background debounced persistence worker keeping atomic `save_json` disk I/O
//! completely off the UI thread.

use std::{
    path::PathBuf,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

const DEBOUNCE_WINDOW: Duration = Duration::from_millis(250);

enum PersistMessage {
    Snapshot {
        path: PathBuf,
        state: Box<fsociety_store::PersistentState>,
    },
    #[cfg(test)]
    Flush(mpsc::Sender<()>),
}

#[derive(Clone)]
pub struct PersistWorker {
    tx: Option<mpsc::Sender<PersistMessage>>,
}

impl PersistWorker {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        let spawned = thread::Builder::new()
            .name("fsociety-persist".to_owned())
            .spawn(move || run_worker(rx))
            .is_ok();
        Self {
            tx: spawned.then_some(tx),
        }
    }

    /// Queue a snapshot to be atomically persisted off the UI thread.
    /// Rapid bursts within 250 ms coalesce into a single write.
    /// Falls back to a direct atomic write if no worker thread is available.
    pub fn schedule(&self, path: PathBuf, state: fsociety_store::PersistentState) {
        if let Some(tx) = self.tx.as_ref() {
            if tx
                .send(PersistMessage::Snapshot {
                    path: path.clone(),
                    state: Box::new(state.clone()),
                })
                .is_ok()
            {
                return;
            }
        }
        if let Err(error) = fsociety_store::save_json(&path, &state) {
            eprintln!("Could not save local storefront state: {error}");
        }
    }

    #[cfg(test)]
    pub fn flush(&self) {
        if let Some(tx) = self.tx.as_ref() {
            let (done_tx, done_rx) = mpsc::channel();
            if tx.send(PersistMessage::Flush(done_tx)).is_ok() {
                let _ = done_rx.recv_timeout(Duration::from_secs(3));
            }
        }
    }
}

fn run_worker(rx: mpsc::Receiver<PersistMessage>) {
    let mut pending: Option<(PathBuf, Box<fsociety_store::PersistentState>, Instant)> = None;

    loop {
        let wait = pending
            .as_ref()
            .map(|(_, _, deadline)| deadline.saturating_duration_since(Instant::now()));
        match wait {
            None => match rx.recv() {
                Ok(PersistMessage::Snapshot { path, state }) => {
                    pending = Some((path, state, Instant::now() + DEBOUNCE_WINDOW));
                }
                #[cfg(test)]
                Ok(PersistMessage::Flush(done)) => {
                    let _ = done.send(());
                }
                Err(_) => break,
            },
            Some(timeout) => match rx.recv_timeout(timeout) {
                Ok(PersistMessage::Snapshot { path, state }) => {
                    pending = Some((path, state, Instant::now() + DEBOUNCE_WINDOW));
                }
                #[cfg(test)]
                Ok(PersistMessage::Flush(done)) => {
                    if let Some((path, state, _)) = pending.take() {
                        if let Err(error) = fsociety_store::save_json(&path, &state) {
                            eprintln!("Could not save local storefront state: {error}");
                        }
                    }
                    let _ = done.send(());
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    if let Some((path, state, _)) = pending.take() {
                        if let Err(error) = fsociety_store::save_json(&path, &state) {
                            eprintln!("Could not save local storefront state: {error}");
                        }
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    if let Some((path, state, _)) = pending.take() {
                        let _ = fsociety_store::save_json(&path, &state);
                    }
                    break;
                }
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn coalesces_rapid_snapshots_and_writes_atomically() {
        let dir =
            std::env::temp_dir().join(format!("fsociety-persist-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("state.json");
        let worker = PersistWorker::new();

        for i in 0..5 {
            let mut state = fsociety_store::PersistentState::default();
            state.push_recent_search(&format!("query-{i}"));
            worker.schedule(path.clone(), state);
        }
        worker.flush();

        let loaded: fsociety_store::PersistentState = fsociety_store::load_json(&path);
        assert_eq!(loaded.recent_searches, vec!["query-4".to_owned()]);
        let _ = fs::remove_dir_all(&dir);
    }
}
