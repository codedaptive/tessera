//! clack's symbol set for a terminal.

use super::supports_unicode;
use super::ClackSymbols;
use super::ASCII_CLACK;
use super::UNICODE_CLACK;

/// `UNICODE_CLACK` when `supports_unicode` says yes with `CODEGRAPH_ASCII` and `CODEGRAPH_UNICODE` read as unset,
/// else `ASCII_CLACK`; `env` reads one environment variable and `windows` is whether this is Windows. clack decides
/// with `is-unicode-supported` (`@clack/prompts` 1.3.0), which reads neither of those two names.
pub fn clack_symbols_for(env: &dyn Fn(&str) -> Option<String>, windows: bool) -> ClackSymbols {
    let clack_env = |name: &str| match name {
        "CODEGRAPH_ASCII" | "CODEGRAPH_UNICODE" => None,
        _ => env(name),
    };
    if supports_unicode(&clack_env, windows) {
        UNICODE_CLACK
    } else {
        ASCII_CLACK
    }
}
