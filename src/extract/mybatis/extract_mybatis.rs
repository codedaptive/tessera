//! `extract_mybatis`: the fork's `MyBatisExtractor` (`src/extraction/mybatis-extractor.ts`), the extractor for
//! every XML file.

use std::time::{Instant, SystemTime, UNIX_EPOCH};

use super::super::js::{js_view, line_number, line_starts};
use super::{
    find_mapper_root, include_refids, include_target, quoted_attr, scan_statements, statement_node, strip_xml_comments,
    xml_file_node,
};
use crate::shared::{Edge, EdgeKind, ExtractionResult, ReferenceKind, UnresolvedReference};

/// The extraction of the XML file `file_path` with text `source`. Every file gets its file node (`xml_file_node`).
/// A MyBatis 3 `<mapper namespace>` or iBatis 2 `<sqlMap>` file also gets a method node per statement element with
/// an `id` (`<select>`, `<insert>`, `<update>`, `<delete>`, `<sql>`, and for iBatis `<statement>` and
/// `<procedure>`), each with a `contains` edge from the file node, and a `references` reference (column 0) from the
/// statement to every `<include refid>` in it. Any other XML (Maven, Spring, log4j) gets the file node alone.
/// XML comments are blanked first (`strip_xml_comments`), so commented-out statements and includes give nothing.
/// Offsets are UTF-16 units, as in the fork; nothing here fails, so `errors` stays empty. `duration_ms` is the wall
/// time of the whole call.
pub(crate) fn extract_mybatis(file_path: &str, source: &str) -> ExtractionResult {
    let started = Instant::now();
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0);
    let units = strip_xml_comments(&source.encode_utf16().collect::<Vec<u16>>());
    let view = js_view(&units);
    let file = xml_file_node(file_path, &view, now);
    let file_id = file.id.clone();
    let mut result = ExtractionResult { nodes: vec![file], ..ExtractionResult::default() };
    if let Some(root) = find_mapper_root(&units, &view) {
        let starts = line_starts(&view);
        for stmt in scan_statements(&view, &root) {
            let Some(id) = quoted_attr(&units[stmt.attrs.clone()], "id") else { continue };
            let node = statement_node(file_path, &units, &root.namespace, &id, &stmt, &starts, now);
            result.edges.push(Edge {
                source: file_id.clone(),
                target: node.id.clone(),
                kind: EdgeKind::Contains,
                metadata: None,
                line: None,
                column: None,
                provenance: None,
            });
            for (at, refid) in include_refids(&units[stmt.body.clone()]) {
                result.unresolved_references.push(UnresolvedReference {
                    from_node_id: node.id.clone(),
                    reference_name: include_target(&root.namespace, &refid),
                    reference_kind: ReferenceKind::Edge(EdgeKind::References),
                    line: line_number(&starts, stmt.body.start + at),
                    column: 0,
                    file_path: None,
                    language: None,
                    candidates: None,
                    row_id: None,
                });
            }
            result.nodes.push(node);
        }
    }
    result.duration_ms = started.elapsed().as_secs_f64() * 1000.0;
    result
}
