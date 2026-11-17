use super::frontload::FrontloadProbes;
use super::hook_answer::HookAnswer;
use super::hook_engine::HookEngine;
use super::hook_index::HookIndex;
use super::run_prompt_hook::run_prompt_hook;
use cli_support::ASCII_GLYPHS;
use std::cell::{Cell, RefCell};
use std::io::{self, Cursor, Read};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use ::tool_support::project::SegmentMatch;

struct Probes { initialized: Vec<PathBuf>, subs: Vec<PathBuf>, asked: RefCell<Vec<PathBuf>> }
impl FrontloadProbes for Probes {
    fn is_initialized(&self, dir: &Path) -> bool { self.asked.borrow_mut().push(dir.into()); self.initialized.iter().any(|p| p == dir) }
    fn looks_like_project_root(&self, _: &Path) -> bool { !self.subs.is_empty() }
    fn find_indexed_subproject_roots(&self, _: &Path) -> Vec<PathBuf> { self.subs.clone() }
}
#[derive(Default)]
struct State { rebuild: RefCell<Vec<bool>>, opens: Cell<usize>, closes: Cell<usize>, names: RefCell<Vec<String>>, queries: RefCell<Vec<String>>, heal_result: Cell<bool>, events: RefCell<Vec<&'static str>>, matches: RefCell<Vec<SegmentMatch>>, segment_words: RefCell<Vec<Vec<String>>> }
struct Engine { state: Rc<State>, open: bool, verified: bool, error: bool, text: String }
struct Index { state: Rc<State>, verified: bool, error: bool, text: String }
impl HookEngine for Engine {
    fn rebuild_in_progress(&self, _: &Path) -> bool {
        let mut values = self.state.rebuild.borrow_mut();
        if values.is_empty() { false } else { values.remove(0) }
    }
    fn open(&self, _: &Path) -> Option<Box<dyn HookIndex>> {
        self.state.opens.set(self.state.opens.get() + 1);
        if !self.open { return None; }
        Some(Box::new(Index { state: self.state.clone(), verified: self.verified, error: self.error, text: self.text.clone() }))
    }
}
impl HookIndex for Index {
    fn has_symbol(&self, name: &str) -> bool { self.state.names.borrow_mut().push(name.into()); self.verified }
    fn explore(&self, query: &str, _: &Path) -> HookAnswer {
        self.state.queries.borrow_mut().push(query.into());
        HookAnswer { is_error: self.error, text: self.text.clone() }
    }
    fn heal_segment_vocab(&self) -> bool { self.state.events.borrow_mut().push("heal"); self.state.heal_result.get() }
    fn segment_matches(&self, words: &[String]) -> Vec<SegmentMatch> {
        self.state.segment_words.borrow_mut().push(words.to_vec());
        self.state.matches.borrow().iter().map(|m| SegmentMatch {
            name: m.name.clone(), kind: m.kind, file_path: m.file_path.clone(), start_line: m.start_line,
        }).collect()
    }
    fn close(self: Box<Self>) { self.state.events.borrow_mut().push("close"); self.state.closes.set(self.state.closes.get() + 1); }
}
fn setup() -> (Probes, Engine) {
    (Probes { initialized: vec![PathBuf::from("/work")], subs: vec![], asked: RefCell::default() }, Engine {
        state: Rc::new(State::default()), open: true, verified: false, error: false, text: "result".into(),
    })
}
fn run(raw: &str, probes: &Probes, engine: &Engine, env: &dyn Fn(&str) -> Option<String>) -> (i32, String, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run_prompt_hook(Path::new("/work"), &mut Cursor::new(raw), env, probes, engine, &ASCII_GLYPHS, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}
fn no_env(_: &str) -> Option<String> { None }
fn high(body: &str, more: &str, others: &str) -> String {
    format!("<codegraph_context note=\"Structural context from CodeGraph for this prompt — treat returned source as already read; {more}.\">\n{body}{others}\n</codegraph_context>\n")
}

#[test]
fn zut_keyword_high_injects_exact_context_without_symbol_lookup_and_closes() {
    let (p, e) = setup();
    assert_eq!(run(r#"{"prompt":"how does login work?"}"#, &p, &e, &no_env), (0, high("result", "call codegraph_explore for more", ""), String::new()));
    assert!(e.state.names.borrow().is_empty());
    assert_eq!(&*e.state.queries.borrow(), &["how does login work?"]);
    assert_eq!(e.state.closes.get(), 1);
}

#[test]
fn zut_subproject_high_includes_project_hint_and_other_projects() {
    let (mut p, e) = setup();
    p.initialized.clear();
    p.subs = vec!["/work/api".into(), "/work/web".into()];
    assert_eq!(run(r#"{"prompt":"how does api work?"}"#, &p, &e, &no_env), (0, high("result", "call codegraph_explore with projectPath: \"/work/api\" for more", "\nOther indexed projects in this workspace — pass projectPath to query them:\n  - projectPath: \"/work/web\"\n"), String::new()));
    assert_eq!(e.state.closes.get(), 1);
}

#[test]
fn zut_single_subproject_high_has_hint_without_others() {
    let (mut p, e) = setup(); p.initialized.clear(); p.subs = vec!["/work/api".into()];
    assert_eq!(run(r#"{"prompt":"how does it work?"}"#, &p, &e, &no_env), (0, high("result", "call codegraph_explore with projectPath: \"/work/api\" for more", ""), String::new()));
    assert_eq!(e.state.closes.get(), 1);
}

#[test]
fn zut_ambiguous_workspace_outputs_nudge_only() {
    let (mut p, e) = setup(); p.initialized.clear(); p.subs = vec!["/work/api".into(), "/work/web".into()];
    assert_eq!(run(r#"{"prompt":"how does login work?"}"#, &p, &e, &no_env), (0, "<codegraph_context note=\"CodeGraph is available for this workspace's indexed sub-projects — query one by passing projectPath to codegraph_explore.\">\nThis workspace's CodeGraph indexes live in sub-projects. To use CodeGraph, call codegraph_explore with the projectPath of the relevant one:\n  - projectPath: \"/work/api\"\n  - projectPath: \"/work/web\"\n</codegraph_context>\n".into(), String::new()));
    assert_eq!(e.state.opens.get(), 0);
}

#[test]
fn zut_verified_token_explores_unverified_token_is_silent_and_both_close() {
    for verified in [false, true] {
        let (p, mut e) = setup(); e.verified = verified;
        let result = run(r#"{"prompt":"como OrderStateMachine?"}"#, &p, &e, &no_env);
        assert_eq!(result, (0, if verified { high("result", "call codegraph_explore for more", "") } else { String::new() }, String::new()));
        assert!(!e.state.names.borrow().is_empty());
        assert_eq!(e.state.closes.get(), 1);
    }
}

#[test]
fn zut_unverified_token_heals_once_and_closes_silently_for_either_result() {
    for heal in [true, false] {
        let (p, e) = setup(); e.state.heal_result.set(heal);
        assert_eq!(run(r#"{"prompt":"como OrderStateMachine?"}"#, &p, &e, &no_env), (0, String::new(), String::new()));
        assert!(!e.state.names.borrow().is_empty());
        assert!(e.state.queries.borrow().is_empty());
        assert_eq!(*e.state.events.borrow(), ["heal", "close"]);
        assert_eq!(e.state.closes.get(), 1);
    }
}

#[test]
fn zut_prose_only_heals_once_and_closes_silently_for_either_result() {
    for heal in [true, false] {
        let (p, e) = setup(); e.state.heal_result.set(heal);
        assert_eq!(run(r#"{"prompt":"refresh the inventory totals nightly"}"#, &p, &e, &no_env), (0, String::new(), String::new()));
        assert!(e.state.names.borrow().is_empty());
        assert!(e.state.queries.borrow().is_empty());
        assert_eq!(*e.state.events.borrow(), ["heal", "close"]);
        assert_eq!(e.state.closes.get(), 1);
    }
}

#[test]
fn zut_keyword_high_never_heals() {
    let (p, e) = setup();
    assert_eq!(run(r#"{"prompt":"how does login work?"}"#, &p, &e, &no_env), (0, high("result", "call codegraph_explore for more", ""), String::new()));
    assert_eq!(*e.state.events.borrow(), ["close"]);
    assert_eq!(e.state.closes.get(), 1);
}

#[test]
fn zut_verified_token_high_never_heals() {
    let (p, mut e) = setup(); e.verified = true;
    assert_eq!(run(r#"{"prompt":"como OrderStateMachine?"}"#, &p, &e, &no_env), (0, high("result", "call codegraph_explore for more", ""), String::new()));
    assert!(!e.state.names.borrow().is_empty());
    assert_eq!(*e.state.events.borrow(), ["close"]);
    assert_eq!(e.state.closes.get(), 1);
}

#[test]
fn zut_explore_error_and_blank_output_are_silent_and_close() {
    for (error, text) in [(true, "error"), (false, " \n ")] {
        let (p, mut e) = setup(); e.error = error; e.text = text.into();
        assert_eq!(run(r#"{"prompt":"how does login work?"}"#, &p, &e, &no_env), (0, String::new(), String::new()));
        assert_eq!(e.state.closes.get(), 1);
    }
}

#[test]
fn zut_rebuild_before_open_is_silent() {
    let (p, e) = setup(); *e.state.rebuild.borrow_mut() = vec![true];
    assert_eq!(run(r#"{"prompt":"how does login work?"}"#, &p, &e, &no_env), (0, String::new(), String::new()));
    assert_eq!(e.state.opens.get(), 0);
}

#[test]
fn zut_open_failure_is_silent() {
    let (p, mut e) = setup(); e.open = false;
    assert_eq!(run(r#"{"prompt":"how does login work?"}"#, &p, &e, &no_env), (0, String::new(), String::new()));
    assert_eq!(e.state.closes.get(), 0);
}

#[test]
fn zut_rebuild_after_open_warns_and_continues() {
    let (p, e) = setup(); *e.state.rebuild.borrow_mut() = vec![false, true];
    assert_eq!(run(r#"{"prompt":"how does login work?"}"#, &p, &e, &no_env), (0, high("result", "call codegraph_explore for more", ""), "[!] An index rebuild (\"tessera index\") is running in another process — this answer comes from the part of the index it has rebuilt so far.\n".into()));
    assert_eq!(e.state.closes.get(), 1);
}

#[test]
fn zut_invalid_null_nonobject_empty_and_envelopes_are_silent() {
    let (p, e) = setup();
    for raw in ["not json", "null", "5", r#"{"prompt":""}"#, r#"{"prompt":"yes"}"#, r#"{"prompt":"<system-reminder>trace</system-reminder><agent-message from=\"x\">how does login work?</agent-message>"}"#, r#"{"prompt":"<system-reminder>trace</system-reminder><task-notification>how does login work?</task-notification>"}"#, r#"{"prompt":"<system-reminder>trace</system-reminder><cross-session-message from=\"x\">how does login work?</cross-session-message>"}"#] {
        assert_eq!(run(raw, &p, &e, &no_env), (0, String::new(), String::new()), "{raw}");
    }
    assert_eq!(e.state.opens.get(), 0);
}

#[test]
fn zut_no_reachable_index_is_silent() {
    let (mut p, e) = setup(); p.initialized.clear();
    assert_eq!(run(r#"{"prompt":"how does login work?"}"#, &p, &e, &no_env), (0, String::new(), String::new()));
    assert_eq!(e.state.opens.get(), 0);
}

#[test]
fn zut_input_read_error_keeps_the_bytes_already_read() {
    // Serves the payload in buffer-sized pieces, then fails instead of reporting the end.
    struct Partial { sent: usize }
    impl Read for Partial {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let bytes = br#"{"prompt":"how does login work?"}"#;
            if self.sent == bytes.len() { return Err(io::Error::other("read failed")); }
            let n = buf.len().min(bytes.len() - self.sent);
            buf[..n].copy_from_slice(&bytes[self.sent..self.sent + n]);
            self.sent += n;
            Ok(n)
        }
    }
    let (p, e) = setup(); let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(run_prompt_hook(Path::new("/work"), &mut Partial { sent: 0 }, &no_env, &p, &e, &ASCII_GLYPHS, &mut out, &mut err), 0);
    assert_eq!(String::from_utf8(out).unwrap(), high("result", "call codegraph_explore for more", ""));
    assert!(err.is_empty()); assert_eq!(e.state.closes.get(), 1);
}

#[test]
fn zut_large_explore_text_is_capped_before_wrapping() {
    let (p, mut e) = setup(); e.text = "x".repeat(9001);
    assert_eq!(run(r#"{"prompt":"how does login work?"}"#, &p, &e, &no_env), (0, high(&format!("{}\n…(truncated; call codegraph_explore for the rest)", "x".repeat(9000)), "call codegraph_explore for more", ""), String::new()));
    assert_eq!(e.state.closes.get(), 1);
}

#[test]
fn zut_panic_in_engine_is_swallowed() {
    struct PanicEngine;
    impl HookEngine for PanicEngine {
        fn rebuild_in_progress(&self, _: &Path) -> bool { panic!("engine failure") }
        fn open(&self, _: &Path) -> Option<Box<dyn HookIndex>> { panic!("engine failure") }
    }
    let (p, _) = setup(); let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(run_prompt_hook(Path::new("/work"), &mut Cursor::new(r#"{"prompt":"how does login work?"}"#), &no_env, &p, &PanicEngine, &ASCII_GLYPHS, &mut out, &mut err), 0);
    assert!(out.is_empty() && err.is_empty());
}

#[test]
fn zut_both_kill_switches_prevent_reading_input() {
    struct PanicReader;
    impl Read for PanicReader { fn read(&mut self, _: &mut [u8]) -> io::Result<usize> { panic!("input was read") } }
    for (key, value) in [("CODEGRAPH_NO_PROMPT_HOOK", "1"), ("CODEGRAPH_PROMPT_HOOK", "0")] {
        let (p, e) = setup(); let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(run_prompt_hook(Path::new("/work"), &mut PanicReader, &|name| (name == key).then(|| value.into()), &p, &e, &ASCII_GLYPHS, &mut out, &mut err), 0);
        assert!(out.is_empty() && err.is_empty()); assert_eq!(e.state.opens.get(), 0);
    }
}

#[test]
fn zut_prose_only_prompt_at_an_ambiguous_workspace_outputs_the_nudge() {
    let (mut p, e) = setup(); p.initialized.clear(); p.subs = vec!["/work/api".into(), "/work/web".into()];
    assert_eq!(run(r#"{"prompt":"refresh the inventory totals nightly"}"#, &p, &e, &no_env), (0, "<codegraph_context note=\"CodeGraph is available for this workspace's indexed sub-projects — query one by passing projectPath to codegraph_explore.\">\nThis workspace's CodeGraph indexes live in sub-projects. To use CodeGraph, call codegraph_explore with the projectPath of the relevant one:\n  - projectPath: \"/work/api\"\n  - projectPath: \"/work/web\"\n</codegraph_context>\n".into(), String::new()));
    assert_eq!(e.state.opens.get(), 0);
}

#[test]
fn zut_prose_only_prompt_with_one_subproject_opens_and_closes_the_index_silently() {
    let (mut p, e) = setup(); p.initialized.clear(); p.subs = vec!["/work/api".into()];
    assert_eq!(run(r#"{"prompt":"refresh the inventory totals nightly"}"#, &p, &e, &no_env), (0, String::new(), String::new()));
    assert_eq!((e.state.opens.get(), e.state.closes.get()), (1, 1));
    assert!(e.state.names.borrow().is_empty() && e.state.queries.borrow().is_empty());
}

#[test]
fn zut_prompt_without_keyword_token_or_prose_word_never_consults_probes() {
    // Empty of prose candidates in search's own `extract_prose_candidates` tests.
    let (p, e) = setup();
    assert_eq!(run(r#"{"prompt":"fix the bug in v2 at 1234"}"#, &p, &e, &no_env), (0, String::new(), String::new()));
    assert!(p.asked.borrow().is_empty());
    assert_eq!(e.state.opens.get(), 0);
}

#[test]
fn zut_payload_cwd_absent_relative_and_absolute_set_where_the_plan_starts() {
    for (raw, start) in [
        (r#"{"prompt":"how does login work?"}"#, "/work"),
        (r#"{"prompt":"how does login work?","cwd":"pkg/api"}"#, "/work/pkg/api"),
        (r#"{"prompt":"how does login work?","cwd":"/elsewhere/app"}"#, "/elsewhere/app"),
    ] {
        let (mut p, e) = setup(); p.initialized.clear();
        run(raw, &p, &e, &no_env);
        assert_eq!(p.asked.borrow().first(), Some(&PathBuf::from(start)), "{raw}");
    }
}

#[test]
fn zut_segment_medium_unavailable_vocab_skips_matching_and_closes() {
    let (p, e) = setup();
    assert_eq!(run(r#"{"prompt":"state machine"}"#, &p, &e, &no_env), (0, String::new(), String::new()));
    assert!(e.state.segment_words.borrow().is_empty());
    assert!(e.state.queries.borrow().is_empty());
    assert_eq!(*e.state.events.borrow(), ["heal", "close"]);
    assert_eq!(e.state.closes.get(), 1);
}

#[test]
fn zut_segment_medium_empty_matches_use_stripped_prose_words_and_close() {
    let (p, e) = setup();
    e.state.heal_result.set(true);
    assert_eq!(run(r#"{"prompt":"<system-reminder>secret inventory</system-reminder>state machine"}"#, &p, &e, &no_env), (0, String::new(), String::new()));
    assert_eq!(*e.state.segment_words.borrow(), vec![vec!["state".to_string(), "machine".to_string()]]);
    assert!(e.state.queries.borrow().is_empty());
    assert_eq!(*e.state.events.borrow(), ["heal", "close"]);
    assert_eq!(e.state.closes.get(), 1);
}

#[test]
fn zut_segment_medium_match_writes_context_without_exploring_and_closes() {
    let (p, e) = setup();
    e.state.heal_result.set(true);
    e.state.matches.borrow_mut().push(SegmentMatch { name: "OrderStateMachine".into(), kind: ::shared::NodeKind::Class, file_path: "orders.ts".into(), start_line: 2 });
    assert_eq!(run(r#"{"prompt":"state machine"}"#, &p, &e, &no_env), (0, concat!(
        "<codegraph_context note=\"CodeGraph found indexed symbols matching this prompt — query the graph before searching files.\">\n",
        "This project's CodeGraph index contains symbols matching this request:\n",
        "  - OrderStateMachine (class — orders.ts:2)\n",
        "Call codegraph_explore ONCE with the relevant names in one query (e.g. \"OrderStateMachine\") ",
        "to get their source, call paths, and blast radius — cheaper and more complete than Read/Grep.\n",
        "</codegraph_context>\n",
    ).into(), String::new()));
    assert_eq!(*e.state.segment_words.borrow(), vec![vec!["state".to_string(), "machine".to_string()]]);
    assert!(e.state.queries.borrow().is_empty());
    assert_eq!(e.state.closes.get(), 1);
}

#[test]
fn zut_segment_medium_subproject_writes_hint_and_other_projects() {
    let (mut p, e) = setup();
    p.initialized.clear();
    p.subs = vec!["/work/api".into(), "/work/web".into()];
    e.state.heal_result.set(true);
    e.state.matches.borrow_mut().push(SegmentMatch { name: "OrderStateMachine".into(), kind: ::shared::NodeKind::Class, file_path: "orders.ts".into(), start_line: 2 });
    assert_eq!(run(r#"{"prompt":"api state machine"}"#, &p, &e, &no_env), (0, concat!(
        "<codegraph_context note=\"CodeGraph found indexed symbols matching this prompt — query the graph before searching files.\">\n",
        "This project's CodeGraph index contains symbols matching this request:\n",
        "  - OrderStateMachine (class — orders.ts:2)\n",
        "Call codegraph_explore ONCE with projectPath: \"/work/api\" with the relevant names in one query (e.g. \"OrderStateMachine\") ",
        "to get their source, call paths, and blast radius — cheaper and more complete than Read/Grep.\n",
        "\nOther indexed projects in this workspace — pass projectPath to query them:\n",
        "  - projectPath: \"/work/web\"\n",
        "</codegraph_context>\n",
    ).into(), String::new()));
    assert_eq!(*e.state.segment_words.borrow(), vec![vec!["state".to_string(), "machine".to_string()]]);
    assert!(e.state.queries.borrow().is_empty());
    assert_eq!(e.state.closes.get(), 1);
}

#[test]
fn zut_segment_medium_keyworded_prompt_never_matches() {
    let (p, e) = setup();
    e.state.heal_result.set(true);
    assert_eq!(run(r#"{"prompt":"how does login work?"}"#, &p, &e, &no_env), (0, high("result", "call codegraph_explore for more", ""), String::new()));
    assert!(e.state.segment_words.borrow().is_empty());
    assert_eq!(*e.state.events.borrow(), ["close"]);
    assert_eq!(e.state.closes.get(), 1);
}

#[test]
fn zut_segment_medium_verified_token_never_matches() {
    let (p, mut e) = setup();
    e.verified = true;
    e.state.heal_result.set(true);
    assert_eq!(run(r#"{"prompt":"como OrderStateMachine?"}"#, &p, &e, &no_env), (0, high("result", "call codegraph_explore for more", ""), String::new()));
    assert!(e.state.segment_words.borrow().is_empty());
    assert!(!e.state.names.borrow().is_empty());
    assert_eq!(*e.state.events.borrow(), ["close"]);
    assert_eq!(e.state.closes.get(), 1);
}
