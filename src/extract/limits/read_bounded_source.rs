//! `read_bounded_source`: read a source file without ever holding more than the size limit plus one byte.

use std::fs::{self, File, Metadata};
use std::io::{self, Read};
use std::path::Path;
use std::time::UNIX_EPOCH;

use super::{BoundedSource, SourceStat, MAX_SOURCE_FILE_SIZE_BYTES};

/// The fork's `readBoundedSourceSync`. A stat before the read is not enough, since the file can grow between the stat
/// and the read (a log, a download, a build output being written), so the open handle is stat'ed again and the read
/// itself stops one byte past the limit. Returns `bytes: None` for an oversize file, with the larger size seen.
///
/// Errors: the path's own I/O errors (`NotFound` for a missing file), and `InvalidInput` ("Source path is not a
/// regular file") for a directory or other non-file.
pub fn read_bounded_source(path: &Path) -> io::Result<BoundedSource> {
    let initial = regular_file(fs::metadata(path)?)?;
    if initial.len() > MAX_SOURCE_FILE_SIZE_BYTES {
        return Ok(BoundedSource { stat: stat_of(&initial, initial.len()), bytes: None });
    }
    let file = File::open(path)?;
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

fn regular_file(metadata: Metadata) -> io::Result<Metadata> {
    if metadata.is_file() {
        Ok(metadata)
    } else {
        Err(io::Error::new(io::ErrorKind::InvalidInput, "Source path is not a regular file"))
    }
}

/// `size` with the metadata's modification time in whole milliseconds (0 when the platform gives none). Public so
/// sync can pre-filter files by size and mtime from a plain `fs::metadata` without reading them.
pub fn stat_of(metadata: &Metadata, size: u64) -> SourceStat {
    let modified_at = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |since| since.as_millis() as i64);
    SourceStat { size, modified_at }
}
