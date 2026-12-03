//! C#'s receiver step (fork `matchMethodCall` as it runs for C#, name-matcher.ts:24374-25546): a dotted call's
//! declared receiver type, then the receiver-name guesses with C#'s rules: a `using` alias names a type, a keyword
//! type receiver takes no guess, the classes a call's namespaces can see come first, and a local of a built-in type
//! reaches only an extension method; and the extension-method checks the by-name guess makes.

mod csharp_receiver;
mod csharp_receiver_guesses;
mod csharp_using_alias;
mod csharp_visible_first;
mod is_csharp_built_in_receiver;
mod is_csharp_extension_element_call;
mod is_csharp_extension_method;
pub(crate) use csharp_receiver::csharp_receiver;
pub(crate) use csharp_visible_first::csharp_visible_first;
pub(crate) use is_csharp_built_in_receiver::is_csharp_built_in_receiver;
pub(crate) use is_csharp_extension_element_call::is_csharp_extension_element_call;
pub(crate) use is_csharp_extension_method::is_csharp_extension_method;
#[cfg(test)]
mod csharp_fixture;
#[cfg(test)]
mod csharp_receiver_guesses_tests;
#[cfg(test)]
mod csharp_receiver_tests;
#[cfg(test)]
mod csharp_using_alias_tests;
#[cfg(test)]
mod csharp_visible_first_tests;
#[cfg(test)]
mod is_csharp_built_in_receiver_tests;
#[cfg(test)]
mod is_csharp_extension_element_call_tests;
#[cfg(test)]
mod is_csharp_extension_method_tests;
