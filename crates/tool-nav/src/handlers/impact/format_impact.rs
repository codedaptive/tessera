//! `format_impact`: one unfocused radius as `codegraph_impact` prints it.

use super::format_focused_impact;
use crate::shared::Node;

/// The fork's unfocused `formatImpact`: count every affected symbol, including the definition itself, then
/// group symbols by file in first-seen order. Session-aware handlers use `format_focused_impact` instead.
pub fn format_impact(symbol: &str, nodes: &[Node]) -> String {
    format_focused_impact(symbol, nodes, None)
}
