//! `vb_value_receiver`: a VB.NET receiver holding a value of a type.

use ::resolve_base::context::ResolutionContext;

use super::VbReceiver;
use crate::vbnet::lookup::vb_owners_of;
use crate::vbnet::types::{vb_type_key, VbType};

/// A receiver holding a value of type `t`: its owners (`vb_owners_of`, none for an outside, array or built-in type)
/// and `t` (fork `valueReceiver`, vbnet-receivers.ts:1486-1491). `None` when the type is not known, is `Object`
/// (late-bound), or names two project types.
pub(crate) fn vb_value_receiver(t: Option<VbType>, ctx: &dyn ResolutionContext) -> Option<VbReceiver> {
    let t = t.filter(|t| vb_type_key(t) != "object")?;
    let owners = vb_owners_of(&t, ctx)?;
    Some(VbReceiver { owners, typed: Some(t), ..VbReceiver::default() })
}
