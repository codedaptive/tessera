use super::GlobNode;

/// ECMAScript non-unicode shorthands operate on UTF-16 units; \w is ASCII and \s includes FEFF, not U+0085.
pub(super) fn regex_glob_class(unit: u16) -> Option<GlobNode> {
    let ranges = match unit {
        100 | 68 => vec![(48, 57)],
        119 | 87 => vec![(48, 57), (65, 90), (95, 95), (97, 122)],
        115 | 83 => vec![
            (9, 13),
            (32, 32),
            (160, 160),
            (5760, 5760),
            (8192, 8202),
            (8232, 8233),
            (8239, 8239),
            (8287, 8287),
            (12288, 12288),
            (65279, 65279),
        ],
        _ => return None,
    };
    Some(GlobNode::Class {
        ranges,
        negated: matches!(unit, 68 | 87 | 83),
    })
}
