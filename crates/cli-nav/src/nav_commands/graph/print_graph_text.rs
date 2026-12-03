//! Human-readable CLI `callers` and `callees` answers (`codegraph.ts:2692-2720` at `4fdda779`); `impact`'s text is the
//! codegraph_impact tool's answer.

use super::super::support::js_slice_end;
use super::connection_location;
use super::describe_symbol_node;
use super::relationships;
use super::CollectedDefinition;
use super::GraphAnswer;
use ::cli_support::Glyphs;
use ::shared::EdgeKind;
use std::io::{self, Write};

/// Prints warnings on stdout and keeps each definition's callers or callees in its own section.
pub(super) fn print_graph_text(
    answer: &GraphAnswer<'_>,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    let c = &glyphs.colors;
    if let Some(note) = &answer.note {
        writeln!(out, "{} {note}", c.paint(c.yellow, glyphs.warn))?;
    }
    let ambiguous = answer.collected.len() > 1;
    let title = match answer.command {
        "callers" => "Callers",
        _ => "Callees",
    };
    if ambiguous {
        let count = answer.collected.len();
        writeln!(
            out,
            "{}",
            c.paint(c.bold, &format!(
                "\n{title} of \"{}\" — {count} distinct definitions (narrow with --file):",
                answer.symbol
            ))
        )?;
    }
    for entry in &answer.collected {
        print_connections(answer, entry, ambiguous, title, glyphs, out)?;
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
    let c = &glyphs.colors;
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
        writeln!(
            out,
            "{}",
            c.paint(c.bold, &format!("\n{description} ({count}):\n"))
        )?;
    } else {
        writeln!(
            out,
            "{}",
            c.paint(c.bold, &format!("\n{title} of \"{}\" ({count}):\n", answer.symbol))
        )?;
        writeln!(out, "{}", c.paint(c.dim, &description))?;
    }
    if total == 0 {
        if ambiguous {
            writeln!(out, "{}", c.paint(c.dim, &format!("  (no {})", answer.command)))?;
        } else {
            writeln!(
                out,
                "{} No {} found for \"{}\"",
                c.paint(c.blue, glyphs.info),
                answer.command,
                answer.symbol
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
        writeln!(
            out,
            "{}{}{}",
            c.paint(c.cyan, &format!("{:<12}", node.kind.to_string())),
            c.paint(c.white, &node.name),
            c.paint(c.dim, &format!("{itself}{relation}"))
        )?;
        writeln!(
            out,
            "{}\n",
            c.paint(c.dim, &format!(
                "  {}{}", node.file_path,
                connection_location(answer.command, &entry.edges, node)
            ))
        )?;
    }
    if truncated {
        writeln!(
            out,
            "{}",
            c.paint(c.dim, &format!("Showing {shown} of {total}; pass --limit to widen."))
        )?;
    }
    Ok(())
}
