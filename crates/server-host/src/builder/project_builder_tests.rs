use super::test_builder::RecordingBuilder;
use super::ProjectBuilder;
use std::path::Path;
use std::sync::Arc;

#[test]
fn fresh_sync_defaults_to_none() {
    let builder = RecordingBuilder::default();
    assert!(builder.sync(Path::new("/fresh/root")).is_none());
}

#[test]
fn maintenance_defaults_to_none() {
    let builder = RecordingBuilder::default();
    assert!(builder.run_maintenance().is_none());
}

#[test]
fn a_builder_is_shareable_as_a_trait_object_across_threads() {
    let recording = Arc::new(RecordingBuilder::default());
    let builder: Arc<dyn ProjectBuilder> = recording.clone();
    std::thread::spawn(move || builder.ensure(Path::new("/r/src"), Path::new("/r")))
        .join()
        .unwrap();
    assert_eq!(recording.asked(), ["ensure /r/src /r"]);
}
