//! `read_bounded_source`: read a source file without ever holding more than the size limit plus one byte.

use std::fs::{self, File, Metadata};
use std::io::{self, Read};
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use super::{stat_of, BoundedSource, MAX_SOURCE_FILE_SIZE_BYTES};

/// Follows the fork's `readBoundedSourceSync`, with the non-blocking open from its `readSourceText` on Unix.
/// Checks the path's metadata before opening, refusing non-regular files and returning `bytes: None` for an
/// oversize file without opening it. On Unix, `O_NONBLOCK` keeps a FIFO swapped in after that stat from blocking
/// the open; the handle's fstat then refuses it. Regular-file reads are unaffected; non-Unix opens block.
/// The handle is checked for size after opening and again after reading, and the read stops one byte past the
/// limit because the file can grow between checks. Returns `bytes: None` for an oversize file, with the larger
/// size seen.
///
/// Errors: the path's own I/O errors (`NotFound` for a missing file), and `InvalidInput` ("Source path is not a
/// regular file") for a directory or other non-file.
pub fn read_bounded_source(path: &Path) -> io::Result<BoundedSource> {
    let initial = regular_file(fs::metadata(path)?)?;
    if initial.len() > MAX_SOURCE_FILE_SIZE_BYTES {
        return Ok(BoundedSource { stat: stat_of(&initial, initial.len()), bytes: None });
    }
    let file = open_source(path)?;
    let opened = regular_file(file.metadata()?)?;
    if opened.len() > MAX_SOURCE_FILE_SIZE_BYTES {
        return Ok(BoundedSource { stat: stat_of(&opened, opened.len()), bytes: None });
    }
    let mut bytes = Vec::with_capacity(opened.len() as usize);
    (&file).take(MAX_SOURCE_FILE_SIZE_BYTES + 1).read_to_end(&mut bytes)?;
    let after = file.metadata()?;
    let read = bytes.len() as u64;
    if read > MAX_SOURCE_FILE_SIZE_BYTES || after.len() > MAX_SOURCE_FILE_SIZE_BYTES {
        return Ok(BoundedSource { stat: stat_of(&after, read.max(after.len())), bytes: None });
    }
    Ok(BoundedSource { stat: stat_of(&after, after.len()), bytes: Some(bytes) })
}

#[cfg(unix)]
fn open_source(path: &Path) -> io::Result<File> {
    std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(path)
}

#[cfg(not(unix))]
fn open_source(path: &Path) -> io::Result<File> {
    File::open(path)
}

fn regular_file(metadata: Metadata) -> io::Result<Metadata> {
    if metadata.is_file() {
        Ok(metadata)
    } else {
        Err(io::Error::new(io::ErrorKind::InvalidInput, "Source path is not a regular file"))
    }
}
