//! Namespace prefixes come off drive and UNC paths only; everything else is left as spelled.

use super::strip_win32_namespace_prefix::strip_win32_namespace_prefix;

#[test]
fn drive_and_unc_namespace_paths_lose_their_prefix() {
    let rows = [
        (r"\\?\C:\x", r"C:\x"),
        ("//./c:/x", "c:/x"),
        (r"\\?\UNC\host\share\x", r"\\host\share\x"),
        (r"\\?\unc\host\s", r"\\host\s"),
        (r"\\?\Volume{abc}\x", r"\\?\Volume{abc}\x"),
        (r"\\.\PIPE\x", r"\\.\PIPE\x"),
        (r"C:\x", r"C:\x"),
        ("/etc", "/etc"),
        (r"\\host\share", r"\\host\share"),
    ];
    for (input, expected) in rows {
        assert_eq!(strip_win32_namespace_prefix(input), expected, "input {input}");
    }
}
