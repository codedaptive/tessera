//! The cycles command's complete help text.

use super::cycles_help;

#[test]
fn zut_help_matches_commander_text() {
    assert_eq!(cycles_help(), "Usage: tessera cycles [options] [path]\n\nList circular imports between files (exits 1 when there are any)\n\nOptions:\n  -j, --json  Output as JSON\n  -h, --help  display help for command\n");
}
