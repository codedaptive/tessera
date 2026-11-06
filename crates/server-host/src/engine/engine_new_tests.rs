use super::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::ToolRegistry;
use std::time::Duration;

#[test]
fn holds_the_registry_and_the_table_it_was_given() {
    let idle = Some(Duration::from_secs(5));
    let engine = Engine::new(
        ToolRegistry::new(),
        OpenProjects::new(open_fake_project(), idle),
    );
    assert_eq!(engine.projects.idle_timeout(), idle);
    assert!(engine.projects.roots().is_empty());
    assert!(engine.registry.definitions().is_empty());
}
