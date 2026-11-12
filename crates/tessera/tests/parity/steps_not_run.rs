//! The steps a scenario transcript reports as not run.

/// Each bare `not run: <reason>` line of `side`, with the `== <step>` header it sits under (empty before any
/// header). Lines from the `--- stderr ---` or `--- exit <n> ---` tail on are not part of the transcript.
pub fn steps_not_run(side: &str) -> Vec<(String, String)> {
    let mut step = "";
    let mut skipped = Vec::new();
    for line in side.lines().take_while(|l| !(l.starts_with("--- ") && l.ends_with(" ---"))) {
        if let Some(header) = line.strip_prefix("== ") {
            step = header;
        } else if let Some(reason) = line.strip_prefix("not run: ") {
            skipped.push((step.to_string(), reason.to_string()));
        }
    }
    skipped
}
