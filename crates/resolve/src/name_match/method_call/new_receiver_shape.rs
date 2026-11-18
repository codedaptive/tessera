//! `new_receiver_shape`: the class and method of a `new C().m` reference.

/// A character of the fork's `[\w$]`: JavaScript's `\w` without the `u` flag is ASCII-only.
fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '$'
}

/// The written class and the method of a TS/JS constructor receiver the extractor encodes as `new C().m` (fork
/// `NEW_RECEIVER_SHAPE`, name-matcher.ts:31160-31165, `/^new ([\w$.]+)\(\)\.([\w$]+)$/`): `new m.Logger().info`
/// gives `("m.Logger", "info")`. The class may carry dots anywhere (`new a.().m` gives `"a."`), as the fork's
/// character class allows. `None` when the whole reference is not of that shape.
pub(crate) fn new_receiver_shape(name: &str) -> Option<(&str, &str)> {
    let rest = name.strip_prefix("new ")?;
    let class_end = rest.find(|c: char| !(is_word(c) || c == '.'))?;
    let (class, tail) = rest.split_at(class_end);
    let method = tail.strip_prefix("().")?;
    (!class.is_empty() && !method.is_empty() && method.chars().all(is_word)).then_some((class, method))
}
