use super::{ServeEnv, ServeMode};

#[test]
fn the_default_is_direct_with_nothing_set() {
    let env = ServeEnv::default();
    assert_eq!(env.mode, ServeMode::Direct);
    assert!(env.tools.is_none() && env.state_dir.is_none() && env.home.is_none());
}
