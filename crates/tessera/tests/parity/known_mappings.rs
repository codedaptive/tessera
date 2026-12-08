//! The spellings and counts the normaliser maps in Tessera's answers (the known-differences rows handled by normalising).
use crate::known_difference::KnownDifference;

/// The `(literal, replacement)` pairs of the `normalise` rows of `known`, Tessera's spelling or count first, in the
/// shape normalise_text takes. The caller adds them after the run's path substitutions, so a path holding a mapped
/// spelling (`<RUN>/repo/.codegraph/tessera.db`) has its run folder replaced first. Only Tessera's answers get
/// them: the fork's goldens already carry the fork's spellings.
pub fn known_mappings(known: &[KnownDifference]) -> Vec<(String, String)> {
    known.iter().filter_map(|k| k.normalise.clone()).collect()
}
