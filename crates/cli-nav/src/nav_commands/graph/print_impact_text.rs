//! Definition-local impact sections (`codegraph.ts:2828-2847` at `4fdda779`).

use super::describe_symbol_node;
use super::CollectedDefinition;
use super::GraphAnswer;
use ::cli_support::Glyphs;
use ::shared::Node;
use std::io::{self, Write};

/// Paints impact titles, descriptions, files, kinds and locations; affected-node names stay plain.
pub(super) fn print_impact_text(
    answer: &GraphAnswer<'_>,
    entry: &CollectedDefinition,
    ambiguous: bool,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    let c = &glyphs.colors;
    let description = describe_symbol_node(&entry.group[0]);
    let count = entry.nodes.len();
    if ambiguous {
        writeln!(
            out,
            "{}",
            c.paint(c.bold, &format!("\n{description} — {count} affected symbols:\n"))
        )?;
    } else {
        writeln!(
            out,
            "{}",
            c.paint(c.bold, &format!("\nImpact of changing \"{}\" — {count} affected symbols:\n", answer.symbol))
        )?;
        writeln!(out, "{}", c.paint(c.dim, &description))?;
    }
    let mut by_file: Vec<(&str, Vec<&Node>)> = Vec::new();
    for node in &entry.nodes {
        match by_file.iter_mut().find(|(file, _)| *file == node.file_path) {
            Some((_, nodes)) => nodes.push(node),
            None => by_file.push((&node.file_path, vec![node])),
        }
    }
    for (file, nodes) in by_file {
        writeln!(out, "{}", c.paint(c.cyan, file))?;
        for node in nodes {
            let loc = if node.start_line == 0 {
                String::new()
            } else {
                format!(":{}", node.start_line)
            };
            writeln!(
                out,
                "  {}{}{}",
                c.paint(c.dim, &format!("{:<12}", node.kind.to_string())),
                node.name,
                c.paint(c.dim, &loc)
            )?;
        }
        writeln!(out)?;
    }
    Ok(())
}
