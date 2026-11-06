use super::vapor_group_prefixes::vapor_group_prefixes;

#[test]
fn grouped_variables_then_group_closures_extend_their_existing_prefixes() {
    let groups = vapor_group_prefixes("let api = routes.grouped(\"api\")\nlet users = api.grouped(\"users\")\nusers.group(\":id\") { user in user.get(use: show) }");
    assert_eq!(groups.get("api").map(String::as_str), Some("/api"));
    assert_eq!(groups.get("users").map(String::as_str), Some("/api/users"));
    assert_eq!(
        groups.get("user").map(String::as_str),
        Some("/api/users/:id")
    );
    assert!(vapor_group_prefixes("let tödos = routes.grouped(\"x\")").is_empty());
}
