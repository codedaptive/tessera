//! Pending creation handles and immutable completed exit/group proof live with the root until its disposal.
use std::process::Child;
use std::sync::{Arc, Mutex};

use super::{GuardEvent, GuardProbeProof, GuardProcess, GuardSignal};

#[derive(Default)]
pub struct GuardFixture {
    pub processes: Vec<GuardProcess>,
    pub completed: Vec<GuardProbeProof>,
    pub commands: Vec<Child>,
    pub unowned: Vec<u32>,
    pub signal: GuardSignal,
    pub probe_errno: Option<Option<i32>>,
    pub events: Vec<GuardEvent>,
    pub audit: Option<Arc<Mutex<Vec<GuardEvent>>>>,
}
