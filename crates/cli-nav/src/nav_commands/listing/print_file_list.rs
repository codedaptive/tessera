//! The CLI's flat and language-grouped file lists.

use ::shared::locale_compare;
use ::shared::FileRecord;
use std::io::{self, Write};

/// Prints a linear list, optionally grouped by language with stable count ordering.
pub(crate) fn print_file_list(
    files: &[&FileRecord],
    grouped: bool,
    metadata: bool,
    out: &mut dyn Write,
) -> io::Result<()> {
    let mut groups: Vec<(&str, Vec<&FileRecord>)> = Vec::new();
    if grouped {
        writeln!(out, "\nFiles by Language ({} total):\n", files.len())?;
        for &file in files {
            let language = file.language.as_str();
            match groups.iter_mut().find(|(name, _)| *name == language) {
                Some((_, members)) => members.push(file),
                None => groups.push((language, vec![file])),
            }
        }
        groups.sort_by(|a, b| b.1.len().cmp(&a.1.len()));
    } else {
        writeln!(out, "\nFiles ({}):\n", files.len())?;
        groups.push(("", files.to_vec()));
    }
    for (language, mut members) in groups {
        if grouped {
            writeln!(out, "{language} ({}):", members.len())?;
        }
        members.sort_by(|a, b| locale_compare(&a.path, &b.path));
        for file in members {
            write!(out, "  {}", file.path)?;
            if metadata {
                if grouped {
                    write!(out, " ({} symbols)", file.node_count)?;
                } else {
                    write!(
                        out,
                        " ({}, {} symbols)",
                        file.language.as_str(),
                        file.node_count
                    )?;
                }
            }
            writeln!(out)?;
        }
        if grouped {
            writeln!(out)?;
        }
    }
    Ok(())
}
