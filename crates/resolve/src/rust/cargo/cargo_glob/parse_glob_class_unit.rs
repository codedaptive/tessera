use super::legacy_glob_octal;
use super::parse_glob_escape;
use super::CargoGlobError;
use super::GlobNode;

/// Decode one regex class atom, including Annex B octal/control escapes and shorthand complements.
pub(super) fn parse_glob_class_unit(
    input: &[u16],
    cursor: &mut usize,
) -> Result<Vec<(u16, u16)>, CargoGlobError> {
    let unit = input[*cursor];
    *cursor += 1;
    if unit != 92 {
        return Ok(vec![(unit, unit)]);
    }
    if matches!(input.get(*cursor), Some(48..=57)) {
        let begin = *cursor;
        let limit = if input[begin] <= 51 { 3 } else { 2 };
        while *cursor < begin + limit && input.get(*cursor).is_some_and(|u| matches!(u, 48..=55)) {
            *cursor += 1;
        }
        if begin == *cursor {
            *cursor += 1;
        }
        return Ok(legacy_glob_octal(&input[begin..*cursor])
            .into_iter()
            .map(|u| (u, u))
            .collect());
    }
    if input.get(*cursor) == Some(&98) {
        *cursor += 1;
        return Ok(vec![(8, 8)]);
    }
    if input.get(*cursor) == Some(&99)
        && input
            .get(*cursor + 1)
            .is_some_and(|u| matches!(u, 48..=57 | 95))
    {
        let unit = input[*cursor + 1] % 32;
        *cursor += 2;
        return Ok(vec![(unit, unit)]);
    }
    match parse_glob_escape(input, cursor)? {
        GlobNode::Class { ranges, negated } => {
            Ok(if negated { complement(ranges) } else { ranges })
        }
        GlobNode::Literal(text) => Ok(text.into_iter().map(|u| (u, u)).collect()),
        GlobNode::NamedBackref(_) => Ok(vec![(107, 107)]),
        _ => Ok(Vec::new()),
    }
}

fn complement(mut ranges: Vec<(u16, u16)>) -> Vec<(u16, u16)> {
    ranges.sort();
    let mut out = Vec::new();
    let mut next = 0u32;
    for (a, b) in ranges {
        if next < u32::from(a) {
            if let Ok(start) = u16::try_from(next) {
                out.push((start, a - 1));
            }
        }
        next = u32::from(b) + 1;
    }
    if let Ok(start) = u16::try_from(next) {
        out.push((start, u16::MAX));
    }
    out
}
