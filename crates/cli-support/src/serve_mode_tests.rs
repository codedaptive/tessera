use super::ServeMode;

#[test]
fn the_default_is_a_direct_session() {
    assert_eq!(ServeMode::default(), ServeMode::Direct);
}
