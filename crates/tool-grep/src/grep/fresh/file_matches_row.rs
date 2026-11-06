use ::source_files::hash_content;
use ::source_files::oversize_stamp;
use ::source_files::MAX_SOURCE_FILE_SIZE_BYTES;
use ::shared::FileRecord;
use std::fs::OpenOptions;
use std::io::{self, Read};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::time::UNIX_EPOCH;

/// Port of grep-core.ts `matchesRow`: nonblocking open, descriptor stat, then a bounded content hash if needed.
pub fn file_matches_row(abs: &Path, row: &FileRecord) -> io::Result<bool> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(abs)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Ok(false);
    }
    let modified = match metadata.modified()?.duration_since(UNIX_EPOCH) {
        Ok(duration) => i128::try_from(duration.as_millis()).map_err(io::Error::other)?,
        Err(error) => {
            // mtime floors toward negative infinity, including fractional milliseconds before the epoch.
            let duration = error.duration();
            -i128::try_from(duration.as_nanos().div_ceil(1_000_000)).map_err(io::Error::other)?
        }
    };
    if metadata.len() == row.size && modified == i128::from(row.modified_at) {
        return Ok(true);
    }
    if metadata.len() > MAX_SOURCE_FILE_SIZE_BYTES {
        return Ok(hash_content(&oversize_stamp(metadata.len())) == row.content_hash);
    }
    let mut bytes = Vec::new();
    file.take(MAX_SOURCE_FILE_SIZE_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).map_err(io::Error::other)? > MAX_SOURCE_FILE_SIZE_BYTES {
        return Ok(false);
    }
    Ok(hash_content(&String::from_utf8_lossy(&bytes)) == row.content_hash)
}
