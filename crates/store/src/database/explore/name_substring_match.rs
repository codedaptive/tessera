//! `NameSubstringMatch`: a node and the fork's constant substring score.

use ::shared::Node;

/// A name-substring hit. The LIKE read returns every score as 1.0, without tools-side ranking.
#[derive(Clone, Debug, PartialEq)]
pub struct NameSubstringMatch {
    pub node: Node,
    pub score: f64,
}
