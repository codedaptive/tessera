use std::fs;
use std::path::PathBuf;

use super::{read_bounded_source, MAX_SOURCE_FILE_SIZE_BYTES};

fn source_file(name: &str, bytes: &[u8]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("tessera-bounded-{}-{name}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("source.ts");
    fs::write(&file, bytes).unwrap();
    file
}

#[test]
fn returns_the_bytes_up_to_the_limit_and_none_past_it() {
    let limit = MAX_SOURCE_FILE_SIZE_BYTES as usize;
    for size in [0, 100, limit, limit + 1] {
        let file = source_file(&format!("size{size}"), &vec![b'a'; size]);
        let read = read_bounded_source(&file).unwrap();
        assert_eq!(read.stat.size, size as u64);
        if size > limit {
            assert!(read.bytes.is_none(), "{size}");
        } else {
            assert_eq!(read.bytes.as_ref().map(Vec::len), Some(size));
        }
        fs::remove_dir_all(file.parent().unwrap()).unwrap();
    }
}

#[test]
fn returns_multibyte_source_byte_for_byte() {
    let text = "export const greeting = \"こんにちは 🌿\";";
    let file = source_file("multibyte", text.as_bytes());
    assert_eq!(read_bounded_source(&file).unwrap().bytes.unwrap(), text.as_bytes());
    fs::remove_dir_all(file.parent().unwrap()).unwrap();
}

#[test]
fn records_the_modified_time_in_whole_milliseconds() {
    let file = source_file("mtime", b"x");
    let read = read_bounded_source(&file).unwrap();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
    assert!(read.stat.modified_at > 0 && read.stat.modified_at <= now);
    fs::remove_dir_all(file.parent().unwrap()).unwrap();
}

#[test]
fn refuses_a_directory() {
    let file = source_file("dir", b"x");
    let err = read_bounded_source(file.parent().unwrap()).unwrap_err();
    assert_eq!(err.to_string(), "Source path is not a regular file");
    fs::remove_dir_all(file.parent().unwrap()).unwrap();
}

#[test]
fn a_missing_path_is_not_found() {
    let err = read_bounded_source(std::path::Path::new("/nonexistent/tessera/x.ts")).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::NotFound);
}

#[cfg(unix)]
mod fifo {
    use std::fs;
    use std::os::unix::fs::OpenOptionsExt;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{mpsc, Arc};
    use std::thread::{self, JoinHandle};
    use std::time::{Duration, Instant};

    use super::read_bounded_source;

    const NOT_REGULAR: &str = "Source path is not a regular file";
    const SOURCE: &[u8] = b"export const x = 1;";

    type Outcome = Result<Option<Vec<u8>>, String>;

    fn fresh_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tessera-bounded-fifo-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn make_fifo(path: &Path) {
        let c_path = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
        // SAFETY: c_path is a valid NUL-terminated string that outlives the call.
        assert_eq!(unsafe { libc::mkfifo(c_path.as_ptr(), 0o600) }, 0, "mkfifo {}", path.display());
    }

    fn read_outcome(path: &Path) -> Outcome {
        read_bounded_source(path).map(|read| read.bytes).map_err(|err| err.to_string())
    }

    /// A non-blocking write-open of the FIFO completes a reader blocked in open(2). It fails with ENXIO while no
    /// reader waits, so it is retried until the reader thread ends.
    fn release_and_join<T>(reader: JoinHandle<T>, fifo: &Path) {
        while !reader.is_finished() {
            let _writer = fs::OpenOptions::new().write(true).custom_flags(libc::O_NONBLOCK).open(fifo);
            thread::sleep(Duration::from_millis(1));
        }
        reader.join().unwrap();
    }

    #[test]
    fn fifo_refuses_a_writerless_fifo_at_the_path() {
        let dir = fresh_dir("at-path");
        let path = dir.join("source.ts");
        make_fifo(&path);
        let (tx, rx) = mpsc::channel();
        let reader_path = path.clone();
        let reader = thread::spawn(move || tx.send(read_outcome(&reader_path)).unwrap());
        let outcome = rx.recv_timeout(Duration::from_secs(2));
        release_and_join(reader, &path);
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(outcome.expect("read_bounded_source blocked on a FIFO at the path"), Err(NOT_REGULAR.to_string()));
    }

    #[test]
    fn fifo_never_blocks_when_a_fifo_is_swapped_in_after_the_stat() {
        const CALLS: usize = 20_000;
        let dir = fresh_dir("swap");
        let (path, regular, fifo, stage) =
            (dir.join("source.ts"), dir.join("regular"), dir.join("fifo"), dir.join("stage"));
        fs::write(&regular, SOURCE).unwrap();
        make_fifo(&fifo);
        fs::hard_link(&regular, &path).unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        // The path always names one of the two inodes: each swap hard-links a side name to a stage and renames it over.
        let swapper = {
            let (stop, path, regular, fifo) = (stop.clone(), path.clone(), regular.clone(), fifo.clone());
            thread::spawn(move || {
                for side in [&fifo, &regular].into_iter().cycle() {
                    if stop.load(Ordering::Relaxed) {
                        return;
                    }
                    fs::hard_link(side, &stage).unwrap();
                    fs::rename(&stage, &path).unwrap();
                }
            })
        };
        let (tx, rx) = mpsc::channel();
        let reader = {
            let (stop, path) = (stop.clone(), path.clone());
            thread::spawn(move || while !stop.load(Ordering::Relaxed) && tx.send(read_outcome(&path)).is_ok() {})
        };
        let deadline = Instant::now() + Duration::from_secs(3);
        let mut outcomes = Vec::new();
        let mut blocked = false;
        while !blocked && outcomes.len() < CALLS && Instant::now() < deadline {
            match rx.recv_timeout(Duration::from_millis(250)) {
                Ok(outcome) => outcomes.push(outcome),
                Err(_) => blocked = true,
            }
        }
        stop.store(true, Ordering::Relaxed);
        swapper.join().unwrap();
        drop(rx);
        release_and_join(reader, &fifo);
        fs::remove_dir_all(&dir).unwrap();
        assert!(!blocked, "read_bounded_source blocked in open(2) on a FIFO swapped in, after {} calls", outcomes.len());
        for outcome in outcomes {
            let regular_bytes = matches!(&outcome, Ok(Some(bytes)) if bytes == SOURCE);
            assert!(regular_bytes || outcome == Err(NOT_REGULAR.to_string()), "{outcome:?}");
        }
    }
}
