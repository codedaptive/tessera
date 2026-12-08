//! `ScanConfig`'s default: nothing configured, and the index folder this process's `CODEGRAPH_DIR` sets.

use std::collections::HashMap;

use crate::discover::{env_index_folder, ScanConfig};

impl Default for ScanConfig {
    fn default() -> Self {
        ScanConfig {
            include: Vec::new(),
            exclude: Vec::new(),
            include_ignored: Vec::new(),
            overrides: HashMap::new(),
            index_folder: env_index_folder(),
        }
    }
}
