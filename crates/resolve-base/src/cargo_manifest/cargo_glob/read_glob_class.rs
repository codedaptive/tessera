use super::parse_glob_class_unit;
use super::posix_ranges;
use super::CargoGlobError;
use super::GlobClass;

pub(super) fn read_glob_class(
    input: &[u16],
    begin: usize,
    glob_rules: bool,
) -> Result<GlobClass, CargoGlobError> {
    let negated = input.get(begin) == Some(&94);
    let mut cursor = begin + usize::from(negated);
    let mut class = GlobClass {
        ranges: Vec::new(),
        negated,
        posix: false,
        end: cursor,
        closed: false,
        valid: true,
    };
    while cursor < input.len() {
        if input[cursor] == 93 && (!glob_rules || !class.ranges.is_empty()) {
            class.closed = true;
            break;
        }
        if glob_rules && expand_posix(input, &mut cursor, &mut class) {
            continue;
        }
        if !read_range(input, &mut cursor, &mut class.ranges)? {
            class.valid = false;
            break;
        }
    }
    class.end = cursor;
    Ok(class)
}

fn expand_posix(input: &[u16], cursor: &mut usize, class: &mut GlobClass) -> bool {
    if input.get(*cursor..*cursor + 2) != Some(&[91, 58]) {
        return false;
    }
    class.posix = true;
    let Some(length) = input[*cursor + 2..].windows(2).position(|p| p == [58, 93]) else {
        return false;
    };
    let Some(expanded) = posix_ranges(&input[*cursor + 2..*cursor + 2 + length]) else {
        // Unknown names stay raw: the first ']' closes the class, and no slash exclusion is inserted.
        return false;
    };
    class.ranges.extend(expanded);
    *cursor += length + 4;
    true
}

fn read_range(
    input: &[u16],
    cursor: &mut usize,
    ranges: &mut Vec<(u16, u16)>,
) -> Result<bool, CargoGlobError> {
    let first = parse_glob_class_unit(input, cursor)?;
    if input.get(*cursor) != Some(&45) || input.get(*cursor + 1).is_none_or(|u| *u == 93) {
        ranges.extend(first);
        return Ok(true);
    }
    *cursor += 1;
    let last = parse_glob_class_unit(input, cursor)?;
    match (first.as_slice(), last.as_slice()) {
        ([(a, b)], [(c, d)]) if a == b && c == d => {
            if a > c {
                return Ok(false);
            }
            ranges.push((*a, *c));
        }
        // Annex B permits class escapes at range endpoints, treating '-' literally.
        _ => {
            ranges.extend(first);
            ranges.push((45, 45));
            ranges.extend(last);
        }
    }
    Ok(true)
}
