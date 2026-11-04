//! Keep events observable after disposal. Wait at most 20 s for teardown; expiry diagnoses and returns an unattached audit.
use std::path::Path;
use std::sync::{Arc, Mutex};

use super::{guard_registry_ready, GuardEvent};

pub fn guard_audit(root: &Path) -> Arc<Mutex<Vec<GuardEvent>>> {
    let audit = Arc::new(Mutex::new(Vec::new()));
    let Ok(mut fixtures) = guard_registry_ready(root) else {
        return audit;
    };
    fixtures.entry(root.to_path_buf()).or_default().audit = Some(audit.clone());
    audit
}
