/// Annex B non-unicode DecimalEscape fallback: at most three octal digits, and only values through 255.
pub(super) fn legacy_glob_octal(digits: &[u16]) -> Vec<u16> {
    let limit = if digits.first().is_some_and(|u| *u <= 51) {
        3
    } else {
        2
    };
    let length = digits
        .iter()
        .take(limit)
        .take_while(|u| matches!(u, 48..=55))
        .count();
    if length == 0 {
        return digits.to_vec();
    }
    let mut text = vec![digits[..length]
        .iter()
        .fold(0, |value, unit| value * 8 + unit - 48)];
    text.extend_from_slice(&digits[length..]);
    text
}
