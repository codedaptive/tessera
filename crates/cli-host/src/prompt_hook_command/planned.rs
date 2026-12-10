//! `Planned`: what `hook_plan` answers for one prompt, the gate and the front-load plan, or nothing.

use super::frontload::FrontloadPlan;
use super::gate::Gate;

/// `hook_plan`'s result: `None` for a payload or prompt the hook leaves alone.
pub(super) type Planned = Option<(Gate, FrontloadPlan)>;
