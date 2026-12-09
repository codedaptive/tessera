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
fn sync_paths_defaults_to_none() {
    let builder = RecordingBuilder::default();
    assert!(builder.sync_paths(Path::new("/fresh/root"), &["src/a.rs".into()]).is_none());
}

#[test]
fn register_defaults_to_none() {
    let builder = RecordingBuilder::default();
    assert!(builder.register(Path::new("/r"), "/b", ::builder::registry::ProjectKind::Overlay).is_none());
}

#[test]
fn catch_up_layer_defaults_to_none() {
    let builder = RecordingBuilder::default();
    assert!(builder.catch_up_layer(Path::new("/r"), std::time::Duration::from_secs(1)).is_none());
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
