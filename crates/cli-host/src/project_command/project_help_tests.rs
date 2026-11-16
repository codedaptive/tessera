use super::project_help::project_help;

#[test]
fn zut_project_help_text() {
    assert_eq!(project_help(None), "Usage: tessera project [options] [command]\n\nList, pin, unpin or unregister the projects CodeGraph manages\n\nOptions:\n  -h, --help      display help for command\n\nCommands:\n  list [options]  List registered projects\n  pin <path>      Keep a project open in the CodeGraph MCP server (never\n                  idle-released)\n  unpin <path>    Let a pinned project be idle-released again\n  remove <path>   Unregister a project (deletes nothing)\n  help [command]  display help for command\n");
}

#[test]
fn zut_list_help_text() {
    assert_eq!(project_help(Some("list")), "Usage: tessera project list [options]\n\nList registered projects\n\nOptions:\n  -j, --json  Output as JSON\n  -h, --help  display help for command\n");
}

#[test]
fn zut_pin_help_text() {
    assert_eq!(project_help(Some("pin")), "Usage: tessera project pin [options] <path>\n\nKeep a project open in the CodeGraph MCP server (never idle-released)\n\nOptions:\n  -h, --help  display help for command\n");
}

#[test]
fn zut_unpin_help_text() {
    assert_eq!(project_help(Some("unpin")), "Usage: tessera project unpin [options] <path>\n\nLet a pinned project be idle-released again\n\nOptions:\n  -h, --help  display help for command\n");
}

#[test]
fn zut_remove_help_text() {
    assert_eq!(project_help(Some("remove")), "Usage: tessera project remove [options] <path>\n\nUnregister a project (deletes nothing)\n\nOptions:\n  -h, --help  display help for command\n");
}
