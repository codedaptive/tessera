//! `run_prompt_hook`: the prompt hook's work after its arguments (fork `codegraph.ts` :1697-1858 at `4fdda779`).

use std::io::{Read, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

use ::cli_support::Glyphs;
use ::search::search::segments::extract_prose_candidates;
use ::shared::PROGRAM_NAME;
use serde_json::Value;
use ::tool_support::text::trim_js_whitespace;

use super::context_nudge::context_nudge;
use super::frontload::{plan_frontload, FrontloadPlan, FrontloadProbes};
use super::hook_engine::HookEngine;
use super::payload_text::payload_text;
use super::prompt_text::{
    extract_code_tokens, has_structural_keyword, is_agent_message, is_cross_session_message, is_task_notification,
    strip_system_reminders,
};
use super::structural_context::structural_context;

/// What the gate decided about a prompt worth front-loading.
struct Gate {
    prompt: String,
    keyworded: bool,
    code_tokens: Vec<String>,
}

/// Reads Claude Code's `UserPromptSubmit` payload (`{prompt, cwd, ...}` JSON) from `input` and, for a structural
/// prompt with an index in reach, writes a `<codegraph_context>` block on `out` for Claude to add to the agent's
/// context. The hook must never break the user's prompt: every failure (kill switch, a payload that does not parse,
/// a prompt that is not the user's or not structural, no index, an index that cannot be opened, an explore error,
/// a panic) ends with nothing written on `out` and 0; a caught panic still prints Rust's panic message on stderr,
/// which the fork's silent `catch` does not. `env` looks up an environment variable; `cwd` is the process's.
#[allow(clippy::too_many_arguments)] // The fixed entry (Orc S-150): the payload, its environment and its outputs.
pub(super) fn run_prompt_hook(
    cwd: &Path,
    input: &mut dyn Read,
    env: &dyn Fn(&str) -> Option<String>,
    probes: &dyn FrontloadProbes,
    engine: &dyn HookEngine,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    // A user disables the hook without editing settings.json (CI, low-power machines, preference).
    if env("CODEGRAPH_NO_PROMPT_HOOK").as_deref() == Some("1") || env("CODEGRAPH_PROMPT_HOOK").as_deref() == Some("0")
    {
        return 0;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| hook(cwd, input, probes, engine, glyphs, out, err)));
    0
}

fn hook(
    cwd: &Path,
    input: &mut dyn Read,
    probes: &dyn FrontloadProbes,
    engine: &dyn HookEngine,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) {
    // A read error keeps what arrived before it, as the fork's stream `error` handler does.
    let mut raw = Vec::new();
    let _ = input.read_to_end(&mut raw);
    // `null.prompt` throws in the fork, which ends the hook as silently as a payload that does not parse.
    let Some(payload) = serde_json::from_str::<Value>(&String::from_utf8_lossy(&raw)).ok().filter(|p| !p.is_null())
    else {
        return;
    };
    let Some(gate) = gate(strip_system_reminders(&payload_text(payload.get("prompt")))) else {
        return;
    };
    let payload_cwd = payload_text(payload.get("cwd"));
    let start = if payload_cwd.is_empty() { cwd.to_path_buf() } else { cwd.join(payload_cwd) };
    let plan = plan_frontload(&start, &gate.prompt, probes);
    let text = match &plan.explore_root {
        Some(root) => front_load(cwd, &gate, &plan, root, engine, glyphs, err),
        None if plan.nudge_projects.is_empty() => None,
        // Several indexed sub-projects and none a clear match: say they exist rather than guess one.
        None => Some(format!(
            "<codegraph_context note=\"CodeGraph is available for this workspace's indexed sub-projects — query one by \
             passing projectPath to codegraph_explore.\">\n{}</codegraph_context>\n",
            context_nudge(
                &plan.nudge_projects,
                "This workspace's CodeGraph indexes live in sub-projects. To use CodeGraph, call codegraph_explore \
                 with the projectPath of the relevant one:"
            )
        )),
    };
    if let Some(text) = text {
        let _ = out.write_all(text.as_bytes());
    }
}

/// The prompt the hook acts on, or `None` for one it leaves alone: empty, an envelope the host or another agent
/// wrote, or one with no structural keyword, no code-shaped token and no prose word worth a symbol lookup. A
/// prose-only prompt passes, as in the fork: at a workspace root it still earns the sub-project nudge.
fn gate(prompt: String) -> Option<Gate> {
    if prompt.is_empty()
        || is_task_notification(&prompt)
        || is_agent_message(&prompt)
        || is_cross_session_message(&prompt)
    {
        return None;
    }
    let keyworded = has_structural_keyword(&prompt);
    let code_tokens = if keyworded { Vec::new() } else { extract_code_tokens(&prompt) };
    (keyworded || !code_tokens.is_empty() || !extract_prose_candidates(&prompt).is_empty())
        .then_some(Gate { prompt, keyworded, code_tokens })
}

/// The explore answer for `root`, wrapped for injection, or `None`. A rebuild in another process holds only part
/// of the graph, so the hook answers nothing then; one that starts after the open is only warned about.
fn front_load(
    cwd: &Path,
    gate: &Gate,
    plan: &FrontloadPlan,
    root: &Path,
    engine: &dyn HookEngine,
    glyphs: &Glyphs,
    err: &mut dyn Write,
) -> Option<String> {
    if engine.rebuild_in_progress(root) {
        return None;
    }
    let index = engine.open(root)?;
    if engine.rebuild_in_progress(root) {
        let c = &glyphs.colors;
        let _ = writeln!(
            err,
            "{} An index rebuild (\"{PROGRAM_NAME} index\") is running in another process — this answer comes from \
             the part of the index it has rebuilt so far.",
            c.paint(c.yellow, glyphs.warn)
        );
    }
    // A keyword is signal enough; a code-shaped token must name something in this index. Else the MEDIUM tier heals
    // the vocab (false is the fork's `noop-vocab-empty`); segment matching is not ported (S-150): nothing answers.
    let verified = gate.keyworded || gate.code_tokens.iter().any(|t| index.has_symbol(t));
    let answer = verified.then(|| index.explore(&gate.prompt, cwd));
    if !verified {
        index.heal_segment_vocab();
    }
    index.close();
    // Blank as JavaScript's `trim` sees it.
    let answer = answer.filter(|a| !a.is_error && !trim_js_whitespace(&a.text).is_empty())?;
    Some(structural_context(&answer.text, plan, root))
}
