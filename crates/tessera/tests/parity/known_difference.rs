//! One known difference (docs/RULINGS.md R-1), a row of known-differences.tsv.

/// A difference between the fork and Tessera caused only by the kernel or by a ruling, so not a failure. Each row
/// is handled one of two ways:
/// - `normalise`: a spelling or count Tessera prints where the fork prints another (the program name, an edge total).
///   The normaliser maps `from` (Tessera's) to `to` (the fork's) in Tessera's answers before they are compared;
///   a `from` starting `\<` is mapped only at a word start, and one starting `\R` is a regex whose every match
///   becomes `to`, taken literally (normalise_text);
/// - `answers`: patterns `tool/query@language` (each part may be `*`; language is a samples.tsv language or
///   `corpus` for the mootx01-ce set) naming the answers the difference shows in. The comparer reports a
///   difference in a matching answer as KNOWN with the row's reason. No pattern: the row names a known cause but
///   excuses nothing yet.
///
/// `where_shown`, `difference`, `reason` and `source` are the table's prose columns, kept for the report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnownDifference {
    pub id: String,
    pub normalise: Option<(String, String)>,
    pub answers: Vec<String>,
    pub where_shown: String,
    pub difference: String,
    pub reason: String,
    pub source: String,
}
