//! `depth_label`: the walk's depth as the reports name it.

/// The fork's `depthLabel` (render.ts:45-47): `depth N`, or `full closure` for an unbounded walk.
pub(crate) fn depth_label(depth: Option<u32>) -> String {
    depth.map_or_else(|| "full closure".to_string(), |d| format!("depth {d}"))
}
