//! `parse_target_paths`: the library and binary roots a manifest places with a `path`.

use std::sync::OnceLock;

use regex::Regex;

use super::rust_target_paths::RustTargetPaths;

fn path_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"^path\s*=\s*["']([^"'\n]+)["']"#).expect("literal regex"))
}

/// The target roots a manifest names with a `path` of their own (the fork's `parseTargetPaths`): `[lib] path = "…"`
/// and each `[[bin]] path = "…"` (ripgrep's `crates/core/main.rs`), relative to the manifest's directory. A `#`
/// comment is cut from each line first.
pub(crate) fn parse_target_paths(cargo_toml: &str) -> RustTargetPaths {
    let mut out = RustTargetPaths::default();
    let mut table: Option<bool> = None;
    for raw in cargo_toml.lines() {
        let line = raw.split('#').next().unwrap_or_default().trim();
        if line.starts_with('[') {
            table = match line {
                "[lib]" => Some(true),
                "[[bin]]" => Some(false),
                _ => None,
            };
            continue;
        }
        let Some(is_lib) = table else {
            continue;
        };
        let Some(at) = path_re().captures(line).and_then(|c| c.get(1)) else {
            continue;
        };
        let at = at.as_str().replace('\\', "/");
        if is_lib {
            out.lib = Some(at);
        } else {
            out.bins.push(at);
        }
    }
    out
}
