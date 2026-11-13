//! The CLI graph JSON envelope and its definition-local result lists.

use super::super::support::js_slice_end;
use super::{
    cli_definition, cli_edge, cli_node, own_call_site_lines, relationships, CollectedDefinition, GraphAnswer,
};
use ::shared::Node;
use serde_json::{json, Map, Value};

/// Preserves the fork's key order and omits absent file filters and notes.
pub(super) fn graph_json(answer: &GraphAnswer<'_>) -> Value {
    let impact = answer.command == "impact";
    let mut result = Map::new();
    result.insert("symbol".into(), json!(answer.symbol));
    if impact {
        result.insert("depth".into(), json!(answer.number));
    }
    result.insert(
        "targets".into(),
        json!(answer
            .collected
            .iter()
            .flat_map(|entry| &entry.group)
            .map(|node| cli_definition(std::slice::from_ref(node))["definition"].clone())
            .collect::<Vec<_>>()),
    );
    result.insert("ambiguous".into(), json!(answer.collected.len() > 1));
    result.insert(
        "aggregation".into(),
        json!(if answer.collected.len() > 1 {
            "union"
        } else {
            "definition"
        }),
    );
    if let Some(file) = answer.file {
        result.insert("file".into(), json!(file));
    }
    result.insert("filteredOut".into(), json!(answer.filtered_out));
    if let Some(note) = &answer.note {
        result.insert("note".into(), json!(note));
    }
    result.insert(
        "definitions".into(),
        Value::Array(
            answer
                .collected
                .iter()
                .map(|entry| {
                    let mut definition = cli_definition(&entry.group);
                    append_results(&mut definition, entry, answer, true);
                    Value::Object(definition)
                })
                .collect(),
        ),
    );
    append_results(&mut result, &answer.union, answer, false);
    Value::Object(result)
}

fn append_results(
    result: &mut Map<String, Value>,
    entry: &CollectedDefinition,
    answer: &GraphAnswer<'_>,
    definition: bool,
) {
    if answer.command == "impact" {
        result.insert("nodeCount".into(), json!(entry.nodes.len()));
        result.insert("edgeCount".into(), json!(entry.edges.len()));
        result.insert(
            "affected".into(),
            Value::Array(
                entry
                    .nodes
                    .iter()
                    .map(|node| project_node(node, definition, answer, entry))
                    .collect(),
            ),
        );
        if definition {
            result.insert("edges".into(), entry.edges.iter().map(cli_edge).collect());
        }
        return;
    }
    let total = entry.nodes.len();
    let nodes = &entry.nodes[..js_slice_end(total, answer.number)];
    result.insert(
        answer.command.into(),
        Value::Array(
            nodes
                .iter()
                .map(|node| project_node(node, definition, answer, entry))
                .collect(),
        ),
    );
    if definition {
        result.insert(
            "edges".into(),
            json!(entry
                .edges
                .iter()
                .filter(|edge| {
                    let id = if answer.command == "callers" {
                        &edge.source
                    } else {
                        &edge.target
                    };
                    nodes.iter().any(|node| &node.id == id)
                })
                .map(cli_edge)
                .collect::<Vec<_>>()),
        );
    }
    result.insert("total".into(), json!(total));
    result.insert("limit".into(), json!(answer.number));
    result.insert(
        "truncated".into(),
        json!(total.to_string().parse::<f64>().unwrap_or(f64::INFINITY) > answer.number),
    );
}

fn project_node(
    node: &Node,
    definition: bool,
    answer: &GraphAnswer<'_>,
    entry: &CollectedDefinition,
) -> Value {
    let mut result = Map::new();
    if definition {
        result.insert("id".into(), json!(node.id));
    }
    result.extend(cli_node(node));
    if answer.command != "impact" {
        result.insert(
            "relationships".into(),
            json!(relationships(answer.command, &entry.edges, &node.id)),
        );
        result.insert(
            "lines".into(),
            json!(own_call_site_lines(answer.command, &entry.edges, &node.id)),
        );
        result.insert("recursive".into(), json!(entry.recursive.contains(&node.id)));
    }
    Value::Object(result)
}
