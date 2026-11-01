//! `is_unnamed_test_double`: a test double's method that nothing at the call names.

use super::owner_name::owner_name;
use super::receiver_link::receiver_link;
use super::says_test_double::says_test_double;
use super::split_camel_case::split_camel_case;
use crate::resolve::context::ResolutionContext;
use crate::resolve::types::UnresolvedRef;
use crate::shared::Node;

/// Whether `method` belongs to a test double (`MockedResponse`, `FakeStore`) that neither the receiver's words nor the
/// calling file name (fork `isUnnamedTestDouble`): `resp.json()` is not the one `json` of a `MockedResponse`.
pub(crate) fn is_unnamed_test_double(
    method: &Node,
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> bool {
    let Some(owner) = owner_name(method) else {
        return false;
    };
    if !says_test_double(&split_camel_case(owner).join(" ")) {
        return false;
    }
    if split_camel_case(receiver_link(receiver))
        .iter()
        .any(|w| says_test_double(w))
    {
        return false;
    }
    !ctx.read_file(&r.file_path)
        .unwrap_or_default()
        .contains(owner)
}
