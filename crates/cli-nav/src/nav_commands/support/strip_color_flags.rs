//! Position-independent colour switches are consumed before command parsing.

/// Removes every exact colour switch, including switches after `--`.
pub fn strip_color_flags(args: Vec<String>) -> Vec<String> {
    args.into_iter()
        .filter(|arg| arg != "--color" && arg != "--no-color")
        .collect()
}
