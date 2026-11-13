//! Test support: `LiveHolder`, another live process standing in for another holder of a seed's locks.

use std::path::Path;
use std::process::{Child, Command};

use host_lock::writer::{writer_pid_path, WRITER_LOCK_FILE};

/// A live `sleep`, killed when dropped: a pid that `is_process_alive` answers true for and that is not this process.
pub(crate) struct LiveHolder(Child);

impl LiveHolder {
    pub(crate) fn start() -> LiveHolder {
        LiveHolder(Command::new("sleep").arg("600").spawn().unwrap())
    }

    pub(crate) fn pid(&self) -> u32 {
        self.0.id()
    }

    /// Writes its record to `root`'s `writer.pid`, as that process would have taken the lock, and returns the bytes.
    pub(crate) fn holds_writer_lock(&self, root: &Path) -> Vec<u8> {
        let record = format!("{{\"pid\":{},\"mode\":\"direct\",\"startedAt\":1}}\n", self.pid());
        let path = writer_pid_path(root, WRITER_LOCK_FILE);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &record).unwrap();
        record.into_bytes()
    }
}

impl Drop for LiveHolder {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
