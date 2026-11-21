//! `is_fn_trait_name`: whether a call-shaped path names the `Fn` trait family rather than a function.

/// The trait sugar `Fn(u8) -> u8` and its kin take the shape of a call but name a trait.
const FN_TRAITS: &[&str] = &["Fn", "FnMut", "FnOnce"];
/// The paths std and core give the traits, written with or without a leading `::`. `::core::ops::` is accepted for
/// symmetry with `core::ops::`.
const FN_TRAIT_MODULES: &[&str] = &["std::ops::", "core::ops::", "::std::ops::", "::core::ops::"];

/// True when the call path `name`, as the reader builds it (a leading `::` kept, `$crate` read as `crate`), names
/// `Fn`, `FnMut` or `FnOnce`: one of them bare, or one of them under `FN_TRAIT_MODULES`. The decision is by name
/// alone, whatever is written before or after the path (Orc #15389), so the sugar is never a call wherever it
/// stands: `dyn Fn(u8)`, `where F: Fn(u8) + FnOnce()`, `std::ops::Fn(u8)`. Any other path ending in one of them
/// (`custom::Fn`, `ops::Fn`, `crate::Fn`) is a call. Known difference, accepted by the same ruling: a user item
/// literally named `Fn`, `FnMut` or `FnOnce`, called bare inside a macro body, is not extracted, although the kernel
/// names it.
pub(crate) fn is_fn_trait_name(name: &str) -> bool {
    FN_TRAITS.contains(&name)
        || FN_TRAIT_MODULES.iter().any(|module| {
            name.strip_prefix(module)
                .is_some_and(|last| FN_TRAITS.contains(&last))
        })
}
