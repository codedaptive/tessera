//! `DefaultValue`: the value of an `export default` statement.

/// What an `export default` statement exports.
#[derive(Debug, Clone, PartialEq)]
pub enum DefaultValue {
    /// A function, class or arrow function with no name: no node stands for it.
    Anonymous,
    /// A declaration or binding with this name, whose name starts at byte `name_at` of the code.
    Named {
        name: String,
        name_at: usize,
        declared: bool,
    },
}
