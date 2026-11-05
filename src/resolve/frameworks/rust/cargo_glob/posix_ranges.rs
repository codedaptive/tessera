pub(super) fn posix_ranges(name: &[u16]) -> Option<Vec<(u16, u16)>> {
    Some(match String::from_utf16_lossy(name).as_str() {
        "alnum" => vec![(97, 122), (65, 90), (48, 57)],
        "alpha" => vec![(97, 122), (65, 90)],
        "ascii" => vec![(0, 127)],
        "blank" => vec![(32, 32), (9, 9)],
        "cntrl" => vec![(0, 31), (127, 127)],
        "digit" => vec![(48, 57)],
        "graph" => vec![(33, 126)],
        "lower" => vec![(97, 122)],
        "print" => vec![(32, 126)],
        "punct" => vec![(33, 47), (58, 64), (91, 96), (123, 126)],
        "space" => vec![(9, 13), (32, 32)],
        "upper" => vec![(65, 90)],
        "word" => vec![(65, 90), (97, 122), (48, 57), (95, 95)],
        "xdigit" => vec![(65, 70), (97, 102), (48, 57)],
        _ => return None,
    })
}
