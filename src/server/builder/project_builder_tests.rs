use super::test_builder::RecordingBuilder;
use super::ProjectBuilder;
use std::path::Path;
use std::sync::Arc;

#[test]
fn a_builder_is_shareable_as_a_trait_object_across_threads() {
    let recording = Arc::new(RecordingBuilder::default());
    let builder: Arc<dyn ProjectBuilder> = recording.clone();
    std::thread::spawn(move || builder.ensure(Path::new("/r/src"), Path::new("/r")))
        .join()
        .unwrap();
    assert_eq!(recording.asked(), ["ensure /r/src /r"]);
}
