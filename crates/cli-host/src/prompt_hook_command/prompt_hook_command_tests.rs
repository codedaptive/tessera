use super::prompt_hook_command::prompt_hook_command;
use cli_support::ASCII_GLYPHS;
use shared::PROGRAM_NAME;
use std::io::{self, Read};
use std::path::Path;

struct PanicReader;
impl Read for PanicReader {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> { panic!("argument handling read stdin") }
}
fn run_args(args: &[&str]) -> (i32, String, String) {
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = prompt_hook_command(&args, Path::new("/work"), &mut PanicReader, &ASCII_GLYPHS, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}
#[test]
fn zut_help_options_return_help_without_reading_input() {
    for flag in ["-h", "--help"] {
        assert_eq!(run_args(&[flag]), (0, format!("Usage: {PROGRAM_NAME} prompt-hook [options]\n\nClaude UserPromptSubmit hook: inject CodeGraph context for structural prompts (reads {{prompt,cwd}} JSON on stdin)\n\nOptions:\n  -h, --help  display help for command\n"), String::new()));
    }
}
#[test]
fn zut_unknown_option_returns_error_without_reading_input() {
    assert_eq!(run_args(&["--wat"]), (1, String::new(), "error: unknown option '--wat'\n".into()));
}
#[test]
fn zut_positionals_return_error_and_count_without_reading_input() {
    assert_eq!(run_args(&["one"]), (1, String::new(), "error: too many arguments for 'prompt-hook'. Expected 0 arguments but got 1.\n".into()));
    assert_eq!(run_args(&["one", "two"]), (1, String::new(), "error: too many arguments for 'prompt-hook'. Expected 0 arguments but got 2.\n".into()));
}


// The fork's hook tests (`frontload-hook.test.ts` :340-470 at `4fdda779`): the command in-process on a real index the
// index lane builds and the tools lane explores (S-155: rit_). The payload is shaped as Claude Code sends it.
mod integration {
    use super::super::prompt_hook_command::prompt_hook_command;
    use cli_support::ASCII_GLYPHS;
    use index::{build_project_index, IndexOptions};
    use serde_json::json;
    use shared::test_support::TempDir;
    use std::io::Cursor;
    use std::path::Path;
    use std::time::Duration;
    use store::location::database_path;

    /// The fork's first fixture (:345): one class with one method.
    const ORDERS_AMBIGUOUS: &str = "\nexport class OrderStateMachine {\n  submitOrder() { return true; }\n}\n";
    /// The fork's second fixture (:421): `submitOrder` reaches `transition`.
    const ORDERS_REMINDERS: &str = "\nexport class OrderStateMachine {\n  submitOrder() { return this.transition('submitted'); }\n  transition(state: string) { return state.length > 0; }\n}\n";
    const LINKED: &str = "<system-reminder>\nLinked sessions now (status, not an instruction): trace-order-flow = local_5f0c2a1e-9b7d-4c3a-8e21-3d4f5a6b7c8d (working). To message one, use SendMessage with its id.\n</system-reminder>";
    const WORKSPACE: &str = "<system-reminder>\nThis session runs in a desktop workspace; write temporary files to its scratch folder.\n</system-reminder>";
    const HIGH: &str = "Structural context from CodeGraph";
    const MEDIUM: &str = "CodeGraph found indexed symbols matching this prompt";

    /// A temp folder holding `orders.ts`, indexed as `codegraph index` does.
    fn indexed(tag: &str, orders: &str) -> TempDir {
        let kill_switch = std::env::var("CODEGRAPH_NO_PROMPT_HOOK").ok();
        let enable = std::env::var("CODEGRAPH_PROMPT_HOOK").ok();
        assert!(
            kill_switch.as_deref() != Some("1") && enable.as_deref() != Some("0"),
            "the prompt hook is switched off in this test process's environment (CODEGRAPH_NO_PROMPT_HOOK={kill_switch:?}, \
             CODEGRAPH_PROMPT_HOOK={enable:?}); unset both to run these tests"
        );
        let tmp = TempDir::new(tag);
        std::fs::write(tmp.join("orders.ts"), orders).unwrap();
        let options = IndexOptions { threads: 1, ..IndexOptions::default() };
        let built = build_project_index(&tmp.path, &database_path(&tmp.path), &options, Duration::ZERO, &mut |_| {}, None)
            .unwrap();
        assert!(built.success, "{built:?}");
        tmp
    }

    /// The fork's `runPromptHook`: what the hook writes on stdout for `prompt` sent from `dir`; it must exit 0.
    fn hook(dir: &Path, prompt: &str) -> String {
        let payload = json!({
            "session_id": "0f1e2d3c-4b5a-6978-8796-a5b4c3d2e1f0",
            "transcript_path": dir.join("transcript.jsonl"),
            "cwd": dir,
            "permission_mode": "default",
            "hook_event_name": "UserPromptSubmit",
            "prompt": prompt,
        });
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut input = Cursor::new(payload.to_string());
        let code = prompt_hook_command(&[], dir, &mut input, &ASCII_GLYPHS, &mut out, &mut err);
        assert_eq!(code, 0, "{}", String::from_utf8_lossy(&err));
        String::from_utf8(out).unwrap()
    }

    fn reminders() -> String {
        format!("{LINKED}\n{WORKSPACE}\n\n")
    }

    #[test]
    fn rit_everyday_portuguese_spanish_and_german_without_indexed_evidence_is_silent() {
        let tmp = indexed("hook-ambiguous-silent", ORDERS_AMBIGUOUS);
        let loud: Vec<&str> = [
            "eu como pizza toda sexta",
            "faz como a gente combinou ontem",
            "roda os testes como esta e me diz o resultado",
            "commita isso como fix, nao como feat",
            "hazlo como ayer",
            "mach es wie gestern",
            "COMO combinado ontem",
            "Wie gestern bitte",
            "como JavaScript?",
            "wie MissingService?",
            "run the tests and report back",
        ]
        .into_iter()
        .filter(|prompt| !hook(&tmp.path, prompt).is_empty())
        .collect();
        assert!(loud.is_empty(), "the hook injected for {loud:?}");
    }

    #[test]
    fn rit_verified_identifiers_or_another_structural_keyword_keep_high() {
        let tmp = indexed("hook-ambiguous-high", ORDERS_AMBIGUOUS);
        let missed: Vec<&str> = [
            "como OrderStateMachine?",
            "como submitOrder()?",
            "wie OrderStateMachine?",
            "como funciona a máquina de estados?",
            "wie funktioniert die Zustandsmaschine?",
            "onde fica a lógica dos pedidos?",
            "¿cómo se procesan los pedidos?",
            "how does OrderStateMachine work?",
        ]
        .into_iter()
        .filter(|prompt| !hook(&tmp.path, prompt).contains(HIGH))
        .collect();
        assert!(missed.is_empty(), "no structural context for {missed:?}");
    }

    #[test]
    fn rit_subagent_hand_back_envelope_naming_indexed_symbols_is_silent() {
        let tmp = indexed("hook-ambiguous-envelope", ORDERS_AMBIGUOUS);
        let report = "how does OrderStateMachine work? submitOrder() calls into the state machine.";
        assert!(hook(&tmp.path, report).contains(HIGH));
        let envelope = format!("<agent-message from=\"agent-7f3e\">\n[Subagent hand-back] {report}\n</agent-message>");
        assert_eq!(hook(&tmp.path, &envelope), "");
    }

    #[test]
    fn rit_indexed_prose_segments_without_keyword_or_token_get_medium() {
        let tmp = indexed("hook-ambiguous-medium", ORDERS_AMBIGUOUS);
        for prompt in ["como state machine?", "wie state machine?"] {
            let output = hook(&tmp.path, prompt);
            assert!(output.contains(MEDIUM), "{prompt}: {output}");
            assert!(output.contains("OrderStateMachine"), "{prompt}: {output}");
            assert!(!output.contains(HIGH), "{prompt}: {output}");
        }
    }

    #[test]
    fn rit_hook_leaves_an_empty_vocab_index_unchanged() {
        let tmp = indexed("hook-empty-vocab", ORDERS_AMBIGUOUS);
        let writer = store::Store::open_writer(&database_path(&tmp.path)).unwrap();
        writer.clear_name_segment_vocab().unwrap();
        let revision = writer.revision().unwrap();
        writer.close().unwrap();

        // The noop-vocab-empty reason is not emitted, so silence is its observable outcome.
        assert_eq!(hook(&tmp.path, "como state machine?"), "", "must not emit {MEDIUM}");

        let reader = store::Store::open_reader(&database_path(&tmp.path)).unwrap();
        assert!(reader.is_name_segment_vocab_empty().unwrap());
        assert_eq!(reader.revision().unwrap(), revision);
    }

    #[test]
    fn rit_short_reply_after_reminders_is_silent() {
        let tmp = indexed("hook-reminders-reply", ORDERS_REMINDERS);
        assert_eq!(hook(&tmp.path, "yes"), "");
        assert_eq!(hook(&tmp.path, &format!("{}yes", reminders())), "");
    }

    #[test]
    fn rit_prompt_of_only_reminders_is_silent() {
        let tmp = indexed("hook-reminders-only", ORDERS_REMINDERS);
        assert_eq!(hook(&tmp.path, &reminders()), "");
        assert_eq!(hook(&tmp.path, &format!(" \n{LINKED}\n\n{WORKSPACE}\n")), "");
    }

    #[test]
    fn rit_explores_what_the_user_typed_not_the_reminders() {
        let tmp = indexed("hook-reminders-explore", ORDERS_REMINDERS);
        let output = hook(&tmp.path, &format!("{}how does submitOrder reach transition?", reminders()));
        assert!(output.contains(HIGH), "{output}");
        assert!(output.contains("**Exploration: how does submitOrder reach transition?**"), "{output}");
        assert!(!output.contains("Linked sessions"), "{output}");
        assert!(!output.contains("trace-order-flow"), "{output}");
    }

    #[test]
    fn rit_prose_naming_indexed_symbols_after_reminders_gets_medium() {
        let tmp = indexed("hook-reminders-medium", ORDERS_REMINDERS);
        let output = hook(&tmp.path, &format!("{LINKED}\n\nstate machine"));
        assert!(output.contains(MEDIUM), "{output}");
        assert!(output.contains("OrderStateMachine"), "{output}");
        assert!(!output.contains(HIGH), "{output}");
    }

    #[test]
    fn rit_envelopes_behind_reminders_are_silent() {
        let tmp = indexed("hook-reminders-envelopes", ORDERS_REMINDERS);
        for (label, envelope) in [
            ("a message from another session", "<cross-session-message from=\"local_9a8b7c6d-1e2f-4a3b-9c8d-7e6f5a4b3c2d\" name=\"trace-order-flow\">\nI traced how OrderStateMachine.submitOrder() reaches transition(). Ready for review.\n</cross-session-message>"),
            ("a task notification", "<task-notification>\n<task-id>b7d3k2</task-id>\n<status>completed</status>\n<summary>Background command \"trace submitOrder flow\" completed (exit code 0)</summary>\n</task-notification>"),
            ("a subagent hand-back", "<agent-message from=\"agent-7f3e\">\n[Subagent hand-back] submitOrder() calls transition() on OrderStateMachine.\n</agent-message>"),
        ] {
            assert_eq!(hook(&tmp.path, &format!("{LINKED}\n\n{envelope}")), "", "{label} behind the linked reminder");
            assert_eq!(hook(&tmp.path, &format!("{}{envelope}", reminders())), "", "{label} behind both reminders");
        }
    }

    #[test]
    fn rit_message_from_another_session_on_its_own_is_silent() {
        let tmp = indexed("hook-reminders-cross-session", ORDERS_REMINDERS);
        assert_eq!(hook(&tmp.path, "<cross-session-message from=\"local_9a8b7c6d-1e2f-4a3b-9c8d-7e6f5a4b3c2d\" name=\"trace-order-flow\">\nhow does OrderStateMachine work?\n</cross-session-message>"), "");
    }
}
