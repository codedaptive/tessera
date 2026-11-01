use super::builder_slot::BuilderSlot;
use super::{BuilderOnDemand, ProjectBuilder};
use std::path::Path;

// The program does not exist: a test that started the builder would wait out the client's up wait, so each
// test proves that nothing was started by returning at once with the slot unchanged. The started path runs
// against the real binary in tests/server (`serve_real_tools`).
fn on_demand() -> BuilderOnDemand {
    BuilderOnDemand::new(Path::new("/nonexistent/tessera"), Path::new("/state"))
}

#[test]
fn release_and_stop_before_any_ensure_start_no_builder() {
    let builder = on_demand();
    builder.release(Path::new("/r"));
    assert!(matches!(*builder.slot.lock().unwrap(), BuilderSlot::Idle));
    builder.stop();
    assert!(matches!(
        *builder.slot.lock().unwrap(),
        BuilderSlot::Stopped
    ));
    builder.stop();
    assert!(matches!(
        *builder.slot.lock().unwrap(),
        BuilderSlot::Stopped
    ));
}

#[test]
fn an_ensure_after_stop_starts_no_builder() {
    let builder = on_demand();
    builder.stop();
    builder.ensure(Path::new("/r/src"), Path::new("/r"));
    builder.release(Path::new("/r"));
    assert!(matches!(
        *builder.slot.lock().unwrap(),
        BuilderSlot::Stopped
    ));
}
