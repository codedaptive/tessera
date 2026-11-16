//! `NodeCatalog::refresh`.

use super::load_segment_vocab::load_segment_vocab;
use super::node_catalog::NodeCatalog;
use ::store::CatalogNode;
use ::store::Store;

/// Nodes read per `node_catalog_after` page: large enough that a 200k-node index is 40 reads, small enough that a
/// page never holds much memory twice.
const PAGE: usize = 5_000;

/// Full reads tried before giving up while writes keep landing between the first page and the last.
const ATTEMPTS: usize = 3;

impl NodeCatalog {
    /// Bring the catalog up to the store: one `Store::revision` read when nothing was committed since the last load,
    /// else the whole catalog again, page by page in row order, and the whole segment vocabulary
    /// (`load_segment_vocab`). The store's pages are separate reads, so the revision is read before the first page
    /// and after the vocabulary's last, and the read is repeated while it moved (at most three times; then an error,
    /// and the catalog keeps its old rows and vocabulary).
    pub fn refresh(&mut self, store: &Store) -> Result<(), String> {
        let current = revision(store)?;
        if self.revision == Some(current) {
            return Ok(());
        }
        let mut before = current;
        for _ in 0..ATTEMPTS {
            let rows = all_pages(store)?;
            let vocab = load_segment_vocab(store)?;
            let after = revision(store)?;
            if after == before {
                *self = NodeCatalog::from_rows(rows, vocab, Some(after));
                return Ok(());
            }
            before = after;
        }
        Err(format!(
            "node catalog: the index changed during each of {ATTEMPTS} reads"
        ))
    }
}

fn revision(store: &Store) -> Result<u64, String> {
    store
        .revision()
        .map_err(|err| format!("node catalog: reading the revision: {err}"))
}

/// Every catalog row, in row order.
fn all_pages(store: &Store) -> Result<Vec<CatalogNode>, String> {
    let mut rows: Vec<CatalogNode> = Vec::new();
    loop {
        let after = rows.last().map_or(0, |row| row.row_id);
        let page = store
            .node_catalog_after(after, PAGE)
            .map_err(|err| format!("node catalog: reading a page: {err}"))?;
        if page.is_empty() {
            return Ok(rows);
        }
        rows.extend(page);
    }
}
