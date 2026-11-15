//! `implementations_json`: the `--json` answer (fork 4fdda779 src/bin/codegraph.ts:2968-2983).

use super::super::graph::{cli_definition, cli_node};
use super::{relation_name, ImplementationRow, ImplementationsAnswer};
use serde_json::{json, Map, Value};
use std::slice;

/// Builds the JSON object in the fork's key order. `JSON.stringify` drops undefined values, so an absent `file`,
/// `note` or `via` is left out rather than written as null.
pub(super) fn implementations_json(answer: &ImplementationsAnswer) -> Value {
    let mut top = Map::new();
    top.insert("symbol".into(), json!(answer.symbol));
    top.insert("depth".into(), json!(answer.depth));
    let targets = answer.collected.iter().flat_map(|entry| &entry.group);
    top.insert(
        "targets".into(),
        targets.map(|node| cli_definition(slice::from_ref(node))["definition"].clone()).collect(),
    );
    top.insert("ambiguous".into(), json!(answer.collected.len() > 1));
    if let Some(file) = answer.file {
        top.insert("file".into(), json!(file));
    }
    top.insert("filteredOut".into(), json!(answer.filtered_out));
    if let Some(note) = &answer.note {
        top.insert("note".into(), json!(note));
    }
    let definitions = answer.collected.iter().map(|entry| {
        let mut definition = cli_definition(&entry.group);
        definition.insert("directSubtypes".into(), json!(entry.direct_subtypes));
        definition.insert("bounded".into(), json!(entry.bounded));
        definition.insert("implementations".into(), entry.rows.iter().map(row_json).collect());
        Value::Object(definition)
    });
    top.insert("definitions".into(), definitions.collect());
    Value::Object(top)
}

fn row_json(row: &ImplementationRow) -> Value {
    let mut value = cli_node(&row.node);
    value.insert("qualifiedName".into(), json!(row.node.qualified_name));
    value.insert("language".into(), json!(row.node.language));
    value.insert("relation".into(), json!(relation_name(row.relation)));
    value.insert("depth".into(), json!(row.depth));
    if let Some(via) = &row.via {
        value.insert("via".into(), json!(via));
    }
    value.insert("test".into(), json!(row.test));
    value.insert("synthesized".into(), json!(row.synthesized));
    Value::Object(value)
}
