//! `ChangesSinceIndexOptions::default`: the fork's status probe settings.

use std::time::Instant;

use super::changes_since_index_options::ChangesSinceIndexOptions;
use super::default_measurement_timeout::DEFAULT_MEASUREMENT_TIMEOUT;
use super::load_timeout::load_timeout;
use ::source_files::ScanConfig;

impl Default for ChangesSinceIndexOptions<'_> {
    fn default() -> Self {
        ChangesSinceIndexOptions {
            scan: ScanConfig::default(),
            timeout: load_timeout(&DEFAULT_MEASUREMENT_TIMEOUT),
            clock: &Instant::now,
        }
    }
}
