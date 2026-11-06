//! `parse_pnpm_packages`: the `packages:` list of a pnpm-workspace.yaml.

/// A minimal `packages:` extractor for the one shape pnpm uses (`- 'packages/*'`, `- "apps/*"`, `- tools/build`), so
/// no YAML dependency is needed. A non-blank line that is not indented ends the block.
pub(super) fn parse_pnpm_packages(yaml: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut in_packages = false;
    for line in yaml.lines() {
        let trimmed = line.trim();
        if line
            .trim_start()
            .strip_prefix("packages")
            .is_some_and(|rest| rest.trim_start().starts_with(':'))
        {
            in_packages = true;
            continue;
        }
        if !in_packages {
            continue;
        }
        if let Some(item) = line.trim_start().strip_prefix('-') {
            let item = item.trim();
            let item = item.strip_prefix(['\'', '"']).unwrap_or(item);
            let item = item.strip_suffix(['\'', '"']).unwrap_or(item);
            if !item.is_empty() {
                out.push(item.to_string());
                continue;
            }
        }
        if !trimmed.is_empty() && !line.starts_with(char::is_whitespace) {
            in_packages = false;
        }
    }
    out
}
