//! A creation-owned group leader. Non-opted leaders reserve the group id until teardown reaps them; opted-in
//! leaders may be reaped by a waiter after exit; then teardown must prove group absence without signalling that id.
use std::process::{Child, ExitStatus};

pub struct GuardProcess {
    pub child: Child,
    pub expected: u32,
    pub token: u64,
    pub reap_on_exit: bool,
    pub status: Option<ExitStatus>,
}
