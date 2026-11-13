//! `ScalaShape`: how a bare Scala name is written at its site.

use super::scala_name_at::scala_name_at;
use super::scala_receiver_name::scala_receiver_name;
use ::resolve_base::context::file_lines;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;

/// How a Scala reference's name is written on its line (fork `name-matcher.ts:7678-7684`).
#[derive(Debug, PartialEq)]
pub(crate) enum ScalaShape {
    /// The line cannot be read or does not write the name: every candidate is kept.
    Unread,
    /// A later link of a chain (`fa.iterator.map(f)`: the extractor keeps one receiver level, the line still shows
    /// the dot), with the receiver it is written on (`scala_receiver_name`).
    Chain(String),
    /// Written without a receiver.
    Bare,
}

impl ScalaShape {
    /// Reads the shape of `r` from its line: the first standalone occurrence of the name (`scala_name_at`) is a
    /// chain link when the text before it ends with a dot.
    pub(crate) fn read(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> ScalaShape {
        let line = file_lines(ctx, &r.file_path)
            .zip((r.line as usize).checked_sub(1))
            .and_then(|(lines, index)| lines.into_iter().nth(index));
        let Some((line, at)) = line.and_then(|l| scala_name_at(&l, &r.reference_name).map(|at| (l, at))) else {
            return ScalaShape::Unread;
        };
        let before = &line[..at];
        if before.trim_end().ends_with('.') {
            ScalaShape::Chain(scala_receiver_name(before))
        } else {
            ScalaShape::Bare
        }
    }
}
