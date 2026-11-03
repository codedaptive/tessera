use super::context_retrieval_fixture::context_retrieval_fixture;
use super::*;
#[test]
fn camel_infix_uses_the_announced_substring_read() {
    let d = context_retrieval_fixture("ctx-camel-channel");
    let mut hits = Vec::new();
    context_camel_matches(
        &d.open(),
        "profileInfo",
        &["profileInfo".into()],
        &mut hits,
        3,
    )
    .unwrap();
    assert!(hits.iter().any(|r| r.node.name == "getProfileInfoV2"));
}
