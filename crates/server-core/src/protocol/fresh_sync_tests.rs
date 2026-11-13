use super::{FreshSync, FreshSyncError};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

struct RecordingSync {
    roots: Mutex<Vec<PathBuf>>,
}

impl FreshSync for RecordingSync {
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
        self.roots.lock().unwrap().push(root.to_path_buf());
        Ok(7)
    }
}

#[test]
fn fresh_sync_trait_object_moves_to_another_thread() {
    let recording = Arc::new(RecordingSync { roots: Mutex::new(Vec::new()) });
    let handle: Arc<dyn FreshSync> = recording.clone();

    let answer = std::thread::spawn(move || handle.sync_now(Path::new("/project/root")))
        .join()
        .unwrap();

    assert_eq!(answer, Ok(7));
    assert_eq!(*recording.roots.lock().unwrap(), [PathBuf::from("/project/root")]);
}
