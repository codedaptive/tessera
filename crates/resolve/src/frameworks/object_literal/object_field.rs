//! `ObjectField`: one field of an object literal (4fdda779 frameworks/object-literal.ts:77).

/// A field's value text as written, from after its `:` to the `,` or the end that closes it, and the byte offset of
/// its key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ObjectField<'s> {
    pub(crate) text: &'s str,
    pub(crate) at: usize,
}
