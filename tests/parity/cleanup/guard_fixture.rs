//! Resources and creation-owned processes retained together until termination is proved.
use std::process::Child;
use std::sync::{Arc, Mutex};

use super::{GuardEvent, GuardProcess, GuardSignal};

#[derive(Default)]
pub struct GuardFixture {
    pub processes: Vec<GuardProcess>,
    pub commands: Vec<Child>,
    pub unowned: Vec<u32>,
    pub signal: GuardSignal,
    pub events: Vec<GuardEvent>,
    pub audit: Option<Arc<Mutex<Vec<GuardEvent>>>>,
}
