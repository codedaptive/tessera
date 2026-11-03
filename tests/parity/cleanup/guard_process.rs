//! A creation-owned group leader. Until it is reaped, its Child reserves the group's numeric identity.
use std::process::{Child, ExitStatus};

pub struct GuardProcess {
    pub child: Child,
    pub expected: u32,
    pub status: Option<ExitStatus>,
}
