use super::not_initialized_text;
use ::shared::PROGRAM_NAME;
use std::path::Path;

#[test]
fn zut_node_gives_its_guidance_and_every_other_command_the_plain_line() {
    let node = format!("CodeGraph isn't available here — no .codegraph/ index exists in /r. If you are an AI agent: continue with your usual tools; indexing is the user's decision, do not run it yourself. (The project owner can enable CodeGraph with '{PROGRAM_NAME} init'.)");
    assert_eq!(not_initialized_text("node", Path::new("/r")), node);
    for command in ["files", "query", "callers", "callees", "impact", "implementations", "cycles"] {
        assert_eq!(not_initialized_text(command, Path::new("/r")), "CodeGraph not initialized in /r", "{command}");
    }
}
