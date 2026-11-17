use super::marker_block::{marker_block, marker_block_with};
use ::shared::{PROGRAM_NAME, UNATTENDED_PROGRAM_NAME};

#[test]
fn names_its_root_and_quotes_it_for_sh() {
    let block = marker_block("/r/it's here");
    let lines: Vec<&str> = block.lines().collect();
    assert_eq!(lines.first(), Some(&"# >>> codegraph sync hook >>>"));
    assert_eq!(lines.last(), Some(&"# <<< codegraph sync hook <<<"));
    assert!(lines.contains(&"# codegraph-root: /r/it's here"));
    let run = format!("  ( {UNATTENDED_PROGRAM_NAME} sync '/r/it'\\''s here' >/dev/null 2>&1 & ) >/dev/null 2>&1");
    assert!(lines.contains(&run.as_str()), "{block}");
    assert_eq!(lines.len(), 9);
}

#[test]
fn run_later_commands_name_the_unattended_program_and_the_hint_names_the_program() {
    let block = marker_block("/r");
    assert!(block.contains(&format!("if command -v {UNATTENDED_PROGRAM_NAME} >/dev/null 2>&1; then")), "{block}");
    assert!(block.lines().any(|line| line == format!("  ( {UNATTENDED_PROGRAM_NAME} sync '/r' >/dev/null 2>&1 & ) >/dev/null 2>&1")), "{block}");
    assert!(block.contains(&format!("remove with `{PROGRAM_NAME} uninit`")), "{block}");
    let commands: Vec<&str> = block.lines().filter(|line| !line.starts_with("# >>>") && !line.starts_with("# <<<")).collect();
    assert!(commands.iter().all(|line| !line.contains("codegraph sync") && !line.contains("codegraph uninit")), "{block}");
}

#[test]
fn marker_block_contract_custom_run_later_name_is_used_only_in_both_commands() {
    let block = marker_block_with("/r", "unattended-x");
    let lines: Vec<&str> = block.lines().collect();
    assert!(lines.contains(&"if command -v unattended-x >/dev/null 2>&1; then"));
    assert!(lines.contains(&"  ( unattended-x sync '/r' >/dev/null 2>&1 & ) >/dev/null 2>&1"));
    assert!(lines.iter().any(|line| line.contains(&format!("remove with `{PROGRAM_NAME} uninit`"))));
    assert_eq!(lines.iter().filter(|line| line.contains("unattended-x")).count(), 2);
    assert_eq!(lines.len(), 9);
}

#[test]
fn marker_block_contract_uses_the_unattended_program_name() {
    assert_eq!(marker_block("/r"), marker_block_with("/r", UNATTENDED_PROGRAM_NAME));
}
