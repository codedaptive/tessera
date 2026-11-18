//! The `WalkSource` type: the walker's source text paired with the layer that reads its tree's positions.

use super::PositionLayer;
use std::ops::Deref;

/// The source text a tree was parsed from and the layer that maps the tree's positions to UTF-8 bytes of it.
///
/// It is `Copy` and holds only references, so a hook can take it without borrowing the `ExtractorContext` it
/// came from. It derefs to the text, so code that reads the source as `&str` reads it unchanged.
#[derive(Clone, Copy, Debug)]
pub struct WalkSource<'a> {
    pub text: &'a str,
    pub layer: &'a PositionLayer,
}

impl Deref for WalkSource<'_> {
    type Target = str;

    fn deref(&self) -> &str {
        self.text
    }
}
