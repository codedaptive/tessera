//! Razor's `@using` step (fork index.ts:1955-1963, `getRazorUsings` :3909-3927, `resolveRazorUsing` :3938-3955): a
//! simple name in a `.razor` file resolves through the namespaces its own `@using` lines and the `_Imports.razor` files
//! above it bring in.

mod razor_usings;
mod resolve_razor_using;
pub(super) use resolve_razor_using::resolve_razor_using;
#[cfg(test)]
mod razor_usings_tests;
#[cfg(test)]
mod resolve_razor_using_tests;
