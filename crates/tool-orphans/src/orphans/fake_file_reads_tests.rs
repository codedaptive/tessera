use shared::{FileRecord, Node};
use store::{DominantFileResult, FileReads, StoreError};

pub(super) struct FakeFileReads;
impl FileReads for FakeFileReads {
    fn all_files(&self) -> Result<Vec<FileRecord>, StoreError> { Ok(vec![]) }
    fn file_by_path(&self, _: &str) -> Result<Option<FileRecord>, StoreError> { Ok(None) }
    fn file_hashes(&self) -> Result<Vec<(String, String)>, StoreError> { Ok(vec![]) }
    fn cobol_files_by_stem(&self, _: &str) -> Result<Vec<Node>, StoreError> { Ok(vec![]) }
    fn dominant_file(&self) -> Result<Option<DominantFileResult>, StoreError> { Ok(None) }
}
