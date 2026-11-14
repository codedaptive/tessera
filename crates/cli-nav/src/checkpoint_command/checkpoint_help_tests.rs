use super::checkpoint_help::checkpoint_help;

#[test]
fn help_has_commander_layout_and_fork_descriptions() {
    let help = checkpoint_help();
    let lines: Vec<_> = help.lines().collect();
    assert_eq!(lines[0], format!("Usage: {} checkpoint [options] [path]", shared::PROGRAM_NAME));
    assert_eq!(lines[1], "");
    let options = lines.iter().position(|line| *line == "Options:").unwrap();
    assert_eq!(lines[options - 1], "");
    assert_eq!(lines[2..options - 1].join(" "), "Show the workspace state the index reflects (git HEAD, uncommitted-change hash, files pending); exit 0 fresh, 3 not fresh");
    let first = lines[options + 1];
    assert!(first.starts_with("  --fresh"));
    let column = first.find("Bring the index").unwrap();
    assert_eq!(column, 14);
    let json = lines.iter().position(|line| line.contains("-j, --json")).unwrap();
    let mut description = first[column..].to_string();
    for line in &lines[options + 2..json] {
        assert!(line.starts_with(&" ".repeat(column)));
        description.push(' ');
        description.push_str(line.trim());
    }
    assert_eq!(description, "Bring the index up to date with the working tree first (bounded by CODEGRAPH_FRESH_TIMEOUT_MS, default 30000); a sync still running at the bound is waited for after printing, before exit (bounded by CODEGRAPH_FRESH_SETTLE_TIMEOUT_MS, default 600000)");
    assert_eq!(lines[json], "  -j, --json  Output as JSON");
    assert_eq!(lines[json + 1], "  -h, --help  display help for command");
    assert_eq!(json + 2, lines.len());
    assert!(help.ends_with('\n'));
    assert!(lines.iter().all(|line| line.chars().count() <= 80));
}
