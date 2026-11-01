//! Whether a reference can name a declaration: here its lexical scope (fork `isLexicallyReachable`).

mod is_lexically_reachable;
mod lexical_scope_of;
mod local_declaration_scope;

pub(crate) use is_lexically_reachable::is_lexically_reachable;

#[cfg(test)]
mod is_lexically_reachable_tests;
#[cfg(test)]
mod lexical_scope_of_tests;
#[cfg(test)]
mod local_declaration_scope_tests;
