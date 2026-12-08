//! `XiuForm`: what one Xiu command needs to run, as data.
//! Data only, so it has no sibling test (charter exemption for data-only types).

use serde_json::{Map, Value};

/// One Xiu command: its word, the tool it asks, its operand's name for the missing-argument refusal, whether it
/// takes any number of operands (else exactly one), the tool's arguments built from the operands, and the text
/// form of the tool's JSON answer.
pub(crate) struct XiuForm {
    pub command: &'static str,
    pub tool: &'static str,
    pub operand: &'static str,
    pub variadic: bool,
    pub tool_args: fn(&[String]) -> Map<String, Value>,
    pub render: fn(&Value) -> String,
}
