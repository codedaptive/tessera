//! `FolderSparseness`: what version control says of a layer's folder, for the counts its walk may write.
//!
//! No sibling test: a plain enum, proven through `folder_is_sparse_tests`.

/// The three answers `folder_is_sparse` gives (server spec rule 46).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum FolderSparseness {
    /// The folder holds the whole tree, or has no version control and so no sparse checkout.
    Whole,
    /// A sparse checkout leaves tracked paths out of the folder.
    Sparse,
    /// Version control could not answer.
    Unknown,
}
