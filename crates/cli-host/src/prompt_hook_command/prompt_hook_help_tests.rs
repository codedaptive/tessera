use super::prompt_hook_help::prompt_hook_help;

#[test]
fn zut_help_matches_commander_output() {
    assert_eq!(prompt_hook_help(), "Usage: tessera prompt-hook [options]\n\nClaude UserPromptSubmit hook: inject CodeGraph context for structural prompts (reads {prompt,cwd} JSON on stdin)\n\nOptions:\n  -h, --help  display help for command\n");
}
