/// Find a matching delimiter, ignoring escaped and double-quoted units and, unless matching brackets, bracket contents.
pub(super) fn balanced_end(input: &[u16], start: usize, open: u16, close: u16) -> Option<usize> {
    let mut depth = 0usize;
    let mut quoted = false;
    let mut escaped = false;
    let mut bracket = false;
    for (index, unit) in input.iter().copied().enumerate().skip(start) {
        if escaped {
            escaped = false;
            continue;
        }
        if unit == 92 {
            escaped = true;
            continue;
        }
        if unit == 34 {
            quoted = !quoted;
            continue;
        }
        if quoted {
            continue;
        }
        if open != 91 {
            if unit == 91 {
                bracket = true;
            }
            if unit == 93 {
                bracket = false;
                continue;
            }
            if bracket {
                continue;
            }
        }
        if unit == open {
            depth += 1;
        }
        if unit == close {
            depth = depth.checked_sub(1)?;
            if depth == 0 {
                return Some(index);
            }
        }
    }
    None
}
