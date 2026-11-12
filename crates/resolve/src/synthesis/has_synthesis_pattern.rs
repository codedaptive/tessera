//! `has_synthesis_pattern`: whether a file can feed a ported synthesis pass (fork 4fdda779,
//! callback-synthesizer.ts:5309-5320).

use std::sync::OnceLock;

use regex::Regex;

fn declaration_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\b(?:class|interface|protocol|trait|impl|extends|implements|expect|actual)\b")
            .expect("literal regex")
    })
}

/// True when `file_path` ends in `.go` (any Go file can hold the declarations the interface passes read, fork
/// :5318-5320) or `content` names a declaration word the interface passes read (fork :5317). This covers only the
/// registry rows ported so far (`ifaceEdges`); the fork keeps its gate in step with its passes (fork :5308), so each
/// pass ported adds its own clause here.
pub fn has_synthesis_pattern(file_path: &str, content: &str) -> bool {
    file_path.ends_with(".go") || declaration_re().is_match(content)
}
