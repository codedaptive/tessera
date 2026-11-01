use super::serve_engine::serve_engine;
use crate::server::builder::test_builder::RecordingBuilder;
use crate::server::protocol::ToolRegistry;
use crate::shared::test_repo::TempDir;
use std::sync::Arc;
use std::time::Duration;

#[test]
fn opens_projects_from_their_index_and_without_a_builder_has_none() {
    let tmp = TempDir::new("serve-engine-plain");
    let engine = serve_engine(ToolRegistry::new(), Some(Duration::from_secs(7)), None);
    assert!(engine.builder.is_none());
    assert_eq!(engine.projects.idle_timeout(), Some(Duration::from_secs(7)));
    let Err(refused) = engine.projects.open(&tmp.path) else {
        panic!("a directory with no index opened");
    };
    assert!(
        refused.starts_with("Could not open the CodeGraph database at "),
        "{refused}"
    );
}

#[test]
fn with_a_builder_the_engine_asks_it_and_the_table_releases_through_it() {
    let tmp = TempDir::new("serve-engine-builder");
    let recording = Arc::new(RecordingBuilder::default());
    let engine = serve_engine(ToolRegistry::new(), None, Some(recording.clone()));
    let builder = engine.builder.as_ref().expect("the engine's builder");
    builder.ensure(&tmp.path, &tmp.path);
    engine.projects.release(&tmp.path);
    let path = tmp.path.display();
    assert_eq!(
        recording.asked(),
        [format!("ensure {path} {path}"), format!("release {path}")]
    );
}
