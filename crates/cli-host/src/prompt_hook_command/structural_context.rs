//! `structural_context`: the block the hook injects around an explore answer (fork `codegraph.ts` :1774-1776 and :1794-1801).

use std::path::Path;

use super::context_nudge::context_nudge;
use super::frontload::FrontloadPlan;
use super::prompt_text::{cap_prompt_hook_injection, PROMPT_HOOK_INJECTION_MAX};

/// `answer` from the project at `root`, capped so Claude Code still shows it inline, in a `<codegraph_context>`
/// block. A project found by the sub-project scan is named in the follow-up hint, since the agent's working
/// directory is not its root, and the plan's other sub-projects are listed after the answer.
pub(super) fn structural_context(answer: &str, plan: &FrontloadPlan, root: &Path) -> String {
    let more = if plan.via_sub_scan {
        format!("call codegraph_explore with projectPath: \"{}\" for more", root.display())
    } else {
        "call codegraph_explore for more".to_string()
    };
    let others = if plan.nudge_projects.is_empty() {
        String::new()
    } else {
        let lead = "Other indexed projects in this workspace — pass projectPath to query them:";
        format!("\n{}", context_nudge(&plan.nudge_projects, lead))
    };
    format!(
        "<codegraph_context note=\"Structural context from CodeGraph for this prompt — treat returned source as already \
         read; {more}.\">\n{}{others}\n</codegraph_context>\n",
        cap_prompt_hook_injection(answer, PROMPT_HOOK_INJECTION_MAX)
    )
}
