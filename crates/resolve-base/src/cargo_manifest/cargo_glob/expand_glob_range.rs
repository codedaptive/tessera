use super::parse_glob_class;
use super::CargoGlobError;
use super::GlobNode;

/// Picomatch's default expandRange (parse.js 22–37) sorts token strings and asks RegExp to compile one class.
pub(super) fn expand_glob_range(body: &[u16]) -> Result<GlobNode, CargoGlobError> {
    let mut parts = Vec::new();
    let mut begin = 0;
    let mut index = 0;
    while index + 1 < body.len() {
        if body[index..index + 2] == [46, 46] {
            parts.push(body[begin..index].to_vec());
            index += 2;
            begin = index;
        } else {
            index += 1;
        }
    }
    parts.push(body[begin..].to_vec());
    parts.sort();
    let mut class = vec![91];
    for (index, part) in parts.iter().enumerate() {
        if index > 0 {
            class.push(45);
        }
        class.extend(part);
    }
    class.push(93);
    let parsed = parse_glob_class(&class, &mut 1, false)?;
    if !matches!(parsed, GlobNode::Never) {
        return Ok(parsed);
    }
    // The invalid-range fallback joins escaped arguments with unescaped '..': two JS regex dots, not literal dots.
    let mut nodes = Vec::new();
    for (index, part) in parts.into_iter().enumerate() {
        if index > 0 {
            for _ in 0..2 {
                nodes.push(GlobNode::Class {
                    ranges: vec![(10, 10), (13, 13), (8232, 8233)],
                    negated: true,
                });
            }
        }
        nodes.push(GlobNode::Literal(part));
    }
    Ok(GlobNode::Sequence(nodes))
}
