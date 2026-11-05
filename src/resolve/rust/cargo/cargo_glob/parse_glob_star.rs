use super::GlobNode;

pub(super) fn parse_glob_star(
    input: &[u16],
    index: &mut usize,
    root: bool,
    fastpath: bool,
) -> GlobNode {
    let start = *index;
    while input.get(*index) == Some(&42) {
        *index += 1;
    }
    let segment_start = (start == 0 && root) || (start > 0 && input[start - 1] == 47);
    let two_stars = *index - start == 2;
    if two_stars && (segment_start || start == 0) {
        while input.get(*index..*index + 3) == Some(&[47, 42, 42])
            && input.get(*index + 3).is_none_or(|u| *u == 47)
        {
            *index += 3;
        }
    }
    let globstar =
        two_stars && (segment_start || start == 0) && input.get(*index).is_none_or(|u| *u == 47);
    if globstar && input.get(*index) == Some(&47) {
        *index += 1;
        return GlobNode::Repeat {
            body: Box::new(GlobNode::Sequence(vec![
                GlobNode::Star { globstar: true },
                GlobNode::Literal(vec![47]),
            ])),
            minimum: 0,
            once: true,
        };
    }
    let mut nodes = Vec::new();
    let after_dot =
        start > 0 && input[start - 1] == 46 && (!root || start == 1 || input[start - 2] == 47);
    // Quoted text appends to the preceding token, but a backslash emits a text token (parse.js escape branch).
    let after_quoted_prefix = start > 0
        && input[start - 1] == 34
        && input[..start - 1]
            .iter()
            .rposition(|u| *u == 34)
            .is_some_and(|q| {
                !input[q + 1..start - 1].contains(&92)
                    && ((q == 0 && root) || (q > 0 && input[q - 1] == 47))
            });
    if !fastpath && !globstar && (segment_start || after_dot || after_quoted_prefix) {
        nodes.push(if after_dot {
            GlobNode::NoDotSegment
        } else {
            GlobNode::NoDot
        });
        if *index - start == 1 {
            nodes.push(GlobNode::NonEmpty);
        }
    }
    nodes.push(GlobNode::Star { globstar });
    GlobNode::Sequence(nodes)
}
