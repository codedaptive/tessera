//! `PromptHookCliCommand`: the `prompt-hook` command answered in the machine server (server spec rule 39).

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;

use ::cli_support::GlyphChoice;
use ::server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest};

use super::frontload::StoreProbes;
use super::hook_plan::hook_plan;
use super::run_prompt_hook::run_prompt_hook;
use super::served_hook_engine::ServedHookEngine;

/// The `prompt-hook` command's `CliCommand`, registered under `prompt-hook`.
pub struct PromptHookCliCommand;

impl CliCommand for PromptHookCliCommand {
    /// What the hook writes for the payload in the request's `stdin` (none: an empty payload), launched in the
    /// request's `launch_dir` (`run_prompt_hook`): its front-load plan probes the indexes in the request's data folder
    /// (`folder`) from there, refusing to scan the request's `HOME` when it is non-empty, and opens the one it explores
    /// in that folder through the server's table; its rebuild warning reads that folder's lock. The
    /// hook's output on stdout, which is all the CLI prints; its rebuild warning on stderr, which the CLI drops (the
    /// CLI writes nothing on stderr); always exit 0. A `glyphs` value that is not a glyph choice is an empty answer,
    /// exit 0: the hook never breaks the user's prompt.
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        let request = call.request;
        let Ok(choice) = serde_json::from_value::<GlyphChoice>(request.glyphs.clone()) else {
            return CliCommandAnswer::default();
        };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        run_prompt_hook(
            &request.launch_dir,
            &mut request.stdin.as_deref().unwrap_or_default().as_bytes(),
            &StoreProbes { home: request_home(request), folder: request.folder.clone() },
            &ServedHookEngine { projects: &call.projects, folder: request.folder.as_deref() },
            &choice.glyphs(),
            &mut out,
            &mut err,
        );
        CliCommandAnswer {
            stdout: String::from_utf8_lossy(&out).into_owned(),
            stderr: String::from_utf8_lossy(&err).into_owned(),
            exit_code: 0,
        }
    }

    /// True: the hook's front-load plan picks the index from the payload, as it does in the fork, so the server
    /// picks no root for it and takes `own_index_root`'s.
    fn picks_its_own_index(&self) -> bool {
        true
    }

    /// The root the hook's front-load plan explores for the payload in the request's `stdin`, launched in its
    /// `launch_dir` and probing the request's data folder as `answer` does (`hook_plan`). None for a payload that does not parse, a prompt the
    /// gate leaves alone, or no single indexed project in reach. A panic in the plan is caught here and is None too
    /// (no root, nothing held).
    fn own_index_root(&self, request: &CliCommandRequest) -> Option<PathBuf> {
        let raw = request.stdin.as_deref().unwrap_or_default().as_bytes();
        let probes = StoreProbes { home: request_home(request), folder: request.folder.clone() };
        catch_unwind(AssertUnwindSafe(|| hook_plan(&request.launch_dir, raw, &probes)))
            .ok()
            .flatten()
            .and_then(|(_, plan)| plan.explore_root)
    }
}

/// The home directory the hook refuses to scan: the request's `HOME` when it is non-empty.
fn request_home(request: &CliCommandRequest) -> Option<PathBuf> {
    request.env.get("HOME").filter(|home| !home.is_empty()).map(PathBuf::from)
}
