//! `OrderedJson`: a JSON value whose objects keep the order the file wrote them in.

/// JSON where an object is a list of entries in file order. Resolution depends on that order: the conditions of a
/// package `exports` entry, the keys of `exports`, and equal-specificity `paths` patterns are tried as written, which
/// `serde_json::Value` (sorted keys) loses. A repeated key keeps its first position and its last value, as a JS
/// object does.
#[derive(Debug, Clone, PartialEq)]
pub enum OrderedJson {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<OrderedJson>),
    Object(Vec<(String, OrderedJson)>),
}
