//! `cold_build_delay`: the test knob's wait, read as the fork reads it (4fdda779 cold-build.ts:145-157).

use std::time::Duration;

/// Node's `TIMEOUT_MAX`: `setTimeout` replaces a larger delay with 1 ms.
const TIMEOUT_MAX_MS: f64 = 2_147_483_647.0;

/// How long a cold build waits after taking `rebuild.pid` for the knob's value `raw`, as the fork's `Number(env)`
/// then `setTimeout` would: unset, blank, not a number, not finite or not positive is no wait. A value above
/// `TIMEOUT_MAX` or below 1 fires after 1 ms, as Node's `Timeout` makes it; any other is truncated to whole
/// milliseconds, as Node's timer list files it (`insert`: `MathTrunc(msecs)`).
pub(super) fn cold_build_delay(raw: Option<&str>) -> Option<Duration> {
    let ms = js_number(raw?.trim())?;
    if !ms.is_finite() || ms <= 0.0 {
        return None;
    }
    if !(1.0..=TIMEOUT_MAX_MS).contains(&ms) {
        return Some(Duration::from_millis(1));
    }
    Some(Duration::from_millis(ms.trunc() as u64))
}

/// JS `Number` of a trimmed string, for the values that can wait: blank is none (Number reads it as 0, no wait
/// either); the `0x`, `0o` and `0b` unsigned integer prefixes are read as JS reads them; anything else as a decimal
/// float.
fn js_number(text: &str) -> Option<f64> {
    if text.is_empty() {
        return None;
    }
    let radix = match text.get(..2) {
        Some("0x" | "0X") => 16,
        Some("0o" | "0O") => 8,
        Some("0b" | "0B") => 2,
        _ => return text.parse().ok(),
    };
    let digits = &text[2..];
    if digits.is_empty() {
        return None;
    }
    digits
        .chars()
        .try_fold(0.0, |value: f64, c| c.to_digit(radix).map(|digit| value * f64::from(radix) + f64::from(digit)))
}
