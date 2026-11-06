//! Human-readable CLI graph answers with definition-local counts and headings.

use super::super::support::js_slice_end;
use super::{connection_location, describe_symbol_node, relationships, CollectedDefinition, GraphAnswer};
use ::cli_support::Glyphs;
use ::shared::EdgeKind;
use ::shared::Node;
use std::io::{self, Write};

/// Prints warnings on stdout and keeps each definition's traversal in its own section.
pub(super) fn print_graph_text(
    answer: &GraphAnswer<'_>,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    if let Some(note) = &answer.note {
        writeln!(out, "{} {note}", glyphs.warn)?;
    }
    let ambiguous = answer.collected.len() > 1;
    let title = match answer.command {
        "callers" => "Callers",
        _ => "Callees",
    };
    if ambiguous {
        let count = answer.collected.len();
        if answer.command == "impact" {
            writeln!(out, "\nImpact of changing \"{}\" — {count} distinct definitions (each with its own blast radius; narrow with --file):", answer.symbol)?;
        } else {
            writeln!(
                out,
                "\n{title} of \"{}\" — {count} distinct definitions (narrow with --file):",
                answer.symbol
            )?;
        }
    }
    for entry in &answer.collected {
        if answer.command == "impact" {
            print_impact(answer, entry, ambiguous, out)?;
        } else {
            print_connections(answer, entry, ambiguous, title, glyphs, out)?;
        }
    }
    Ok(())
}

fn print_connections(
    answer: &GraphAnswer<'_>,
    entry: &CollectedDefinition,
    ambiguous: bool,
    title: &str,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    let total = entry.nodes.len();
    let nodes = &entry.nodes[..js_slice_end(total, answer.number)];
    let truncated = total.to_string().parse::<f64>().unwrap_or(f64::INFINITY) > answer.number;
    let shown = nodes.len();
    let count = if truncated {
        format!("{shown} of {total}")
    } else {
        total.to_string()
    };
    let description = describe_symbol_node(&entry.group[0]);
    if ambiguous {
        writeln!(out, "\n{description} ({count}):\n")?;
    } else {
        writeln!(out, "\n{title} of \"{}\" ({count}):\n", answer.symbol)?;
        writeln!(out, "{description}")?;
    }
    if total == 0 {
        if ambiguous {
            writeln!(out, "  (no {})", answer.command)?;
        } else {
            writeln!(
                out,
                "{} No {} found for \"{}\"",
                glyphs.info, answer.command, answer.symbol
            )?;
        }
    }
    for node in nodes {
        let kinds = relationships(answer.command, &entry.edges, &node.id)
            .into_iter()
            .filter(|kind| **kind != EdgeKind::Calls)
            .map(ToString::to_string)
            .collect::<Vec<_>>();
        let relation = if kinds.is_empty() {
            String::new()
        } else {
            format!(" [{}]", kinds.join(", "))
        };
        let itself = if entry.recursive.contains(&node.id) {
            " (calls itself)"
        } else {
            ""
        };
        writeln!(out, "{:<12}{}{itself}{relation}", node.kind.to_string(), node.name)?;
        writeln!(
            out,
            "  {}{}\n",
            node.file_path,
            connection_location(answer.command, &entry.edges, node)
        )?;
    }
    if truncated {
        writeln!(out, "Showing {shown} of {total}; pass --limit to widen.")?;
    }
    Ok(())
}

fn print_impact(
    answer: &GraphAnswer<'_>,
    entry: &CollectedDefinition,
    ambiguous: bool,
    out: &mut dyn Write,
) -> io::Result<()> {
    let description = describe_symbol_node(&entry.group[0]);
    let count = entry.nodes.len();
    if ambiguous {
        writeln!(out, "\n{description} — {count} affected symbols:\n")?;
    } else {
        writeln!(
            out,
            "\nImpact of changing \"{}\" — {count} affected symbols:\n",
            answer.symbol
        )?;
        writeln!(out, "{description}")?;
    }
    let mut by_file: Vec<(&str, Vec<&Node>)> = Vec::new();
    for node in &entry.nodes {
        match by_file.iter_mut().find(|(file, _)| *file == node.file_path) {
            Some((_, nodes)) => nodes.push(node),
            None => by_file.push((&node.file_path, vec![node])),
        }
    }
    for (file, nodes) in by_file {
        writeln!(out, "{file}")?;
        for node in nodes {
            let loc = if node.start_line == 0 {
                String::new()
            } else {
                format!(":{}", node.start_line)
            };
            writeln!(out, "  {:<12}{}{loc}", node.kind.to_string(), node.name)?;
        }
        writeln!(out)?;
    }
    Ok(())
}
