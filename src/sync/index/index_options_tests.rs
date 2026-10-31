use super::IndexOptions;
use crate::extract::ScanConfig;

#[test]
fn the_default_is_the_zero_config_build_without_resolution() {
    let options = IndexOptions::default();
    assert_eq!(options.scan, ScanConfig::default());
    assert_eq!(
        (
            options.threads,
            options.window,
            options.files_per_batch,
            options.resolve_batch
        ),
        (0, 0, 0, 0)
    );
    assert_eq!(options.indexed_at, None);
    assert!(options.context.is_none() && options.imports.is_none() && options.git.is_none());
}
