use super::botlink_argv;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn the_botlink_name_runs_the_botlink_command() {
    for argv0 in [
        "tessera-botLink",
        "/x/bin/tessera-botLink",
        "./tessera-botLink",
    ] {
        assert_eq!(
            botlink_argv(Some(argv0), args(&["ping"])),
            args(&["botlink", "ping"])
        );
    }
    assert_eq!(
        botlink_argv(Some("tessera-botLink"), args(&[])),
        args(&["botlink"])
    );
}

#[test]
fn an_explicit_botlink_is_not_doubled() {
    assert_eq!(
        botlink_argv(Some("tessera-botLink"), args(&["botlink", "list"])),
        args(&["botlink", "list"])
    );
}

#[test]
fn any_other_name_leaves_the_arguments_alone() {
    for argv0 in [
        Some("tessera"),
        Some("/x/tessera-botlink"),
        Some("tessera-botLink-old"),
        None,
    ] {
        assert_eq!(
            botlink_argv(argv0, args(&["serve", "--mcp"])),
            args(&["serve", "--mcp"])
        );
    }
}
