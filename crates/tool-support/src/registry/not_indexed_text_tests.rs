use std::path::Path;

use super::not_indexed_text::not_indexed_text;

#[test]
fn names_the_path_and_the_init_command() {
    assert_eq!(
        not_indexed_text(Path::new("/work/app")),
        "The project at /work/app isn't indexed with codegraph (no .codegraph/ directory found walking up from it), \
         so codegraph cannot query it. Use your built-in tools (Read/Grep/Glob) for that codebase instead. The user \
         can run 'tessera init' in that project to index it."
    );
}
