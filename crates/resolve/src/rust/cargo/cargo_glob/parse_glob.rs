use super::defer_glob;
use super::parse_glob_segment;
use super::validate_glob;
use super::CargoGlobError;
use super::GlobNode;
use super::GlobParse;

pub(super) fn parse_glob(
    input: &[u16],
    captures: &mut usize,
    depth: usize,
    grouped: bool,
    fastpath: bool,
) -> Result<GlobNode, CargoGlobError> {
    // The tokenizer ignores backslashes before '.', '/' and ';' (parse.js 676–682); its fastpath preserves them.
    let mut units = Vec::with_capacity(input.len());
    let mut index = 0;
    while index < input.len() {
        if input[index] == 92 && index + 1 < input.len() {
            if fastpath || !matches!(input[index + 1], 46 | 47 | 59) {
                units.push(92);
            }
            index += 1;
        }
        units.push(input[index]);
        index += 1;
    }
    let mut parser = GlobParse::new(&units);
    defer_glob(&mut parser, 0..units.len(), depth, grouped, fastpath);
    let mut nodes = Vec::new();
    while let Some((range, depth, grouped, fastpath)) = parser.requests.get(nodes.len()).cloned() {
        nodes.push(parse_glob_segment(
            &mut parser,
            range,
            depth,
            grouped,
            fastpath,
        )?);
    }
    let mut node = if nodes.len() == 1 {
        nodes.remove(0)
    } else {
        GlobNode::Program(nodes)
    };
    validate_glob(&mut node, captures);
    Ok(node)
}
