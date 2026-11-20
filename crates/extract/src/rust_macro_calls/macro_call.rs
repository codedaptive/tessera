//! `MacroCall`: one call read from a Rust macro body, named and placed as the kernel names and places a call.

/// A call inside a macro's token tree. `line` is 1-based; `column` counts UTF-16 units from the line start, 0-based;
/// `byte` is the head token's offset in the source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MacroCall {
    pub(crate) name: String,
    pub(crate) line: u32,
    pub(crate) column: u32,
    pub(crate) byte: usize,
}
