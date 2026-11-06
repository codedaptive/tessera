use super::GitAnswer;

#[test]
fn only_a_non_empty_success_has_output() {
    assert_eq!(GitAnswer::Ok("true".into()).stdout(), Some("true"));
    assert_eq!(GitAnswer::Ok(String::new()).stdout(), None);
    assert_eq!(GitAnswer::Exit { status: Some(1), stderr: "x".into() }.stdout(), None);
    assert_eq!(GitAnswer::Unavailable.stdout(), None);
}
