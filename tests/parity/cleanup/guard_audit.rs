//! Keeps boundary events observable after an actual TestDir drop removes its registry entry.
use std::path::Path;
use std::sync::{Arc, Mutex};

use super::{guard_registry, GuardEvent};

pub fn guard_audit(root: &Path) -> Arc<Mutex<Vec<GuardEvent>>> {
    let audit = Arc::new(Mutex::new(Vec::new()));
    guard_registry()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .entry(root.to_path_buf())
        .or_default()
        .audit = Some(audit.clone());
    audit
}
