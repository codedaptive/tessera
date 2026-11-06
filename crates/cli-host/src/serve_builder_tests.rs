use super::serve_builder::serve_builder;
use ::cli_support::ServeEnv;
use std::path::PathBuf;

#[test]
fn no_program_or_a_state_dir_it_cannot_name_gives_no_builder() {
    assert!(serve_builder(&ServeEnv::default()).is_none());
    let relative = ServeEnv {
        builder_program: Some(PathBuf::from("/bin/tessera")),
        state_dir: Some("relative".into()),
        ..ServeEnv::default()
    };
    assert!(serve_builder(&relative).is_none());
}

#[test]
fn a_program_and_a_state_dir_give_a_builder_that_has_not_started() {
    let env = ServeEnv {
        builder_program: Some(PathBuf::from("/nonexistent/tessera")),
        state_dir: Some("/state".into()),
        ..ServeEnv::default()
    };
    let builder = serve_builder(&env).expect("a builder");
    // Nothing has started it (only an ensure does, `BuilderOnDemand`), so these return at once.
    builder.release(std::path::Path::new("/r"));
    builder.stop();
}
