//! An unreaped creation handle authorizes signalling; exit proof requires kernel reaping and an absent group.
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use super::{
    guard_command, guard_observation_round, GuardEvent, GuardObservationController,
    GuardProbeProof, GuardProcess, GuardSignal,
};

pub fn guard_observe(
    process: &mut GuardProcess,
    commands: &mut Vec<Child>,
    signal: GuardSignal,
    probe_errno: Option<Option<i32>>,
    events: &mut Vec<GuardEvent>,
    deadline: Instant,
    mut script: Option<&mut GuardObservationController>,
) -> Result<GuardProbeProof, String> {
    let pid = process.child.id();
    // Non-opted leaders reserve the group id until teardown reaps them, including after exit, so descendants can
    // be signalled. An opted-in leader reaped on exit skips signalling; teardown must still prove group absence.
    if process.status.is_none() {
        events.push(GuardEvent::Signal(pid));
        let outcome = match signal {
            GuardSignal::Kill => Some(guard_command(
                commands,
                Command::new("/bin/sh").args([
                    "-c",
                    "kill -KILL -- \"-$1\"",
                    "sh",
                    &pid.to_string(),
                ]),
                deadline,
            )),
            GuardSignal::ClaimSuccess => None,
        };
        events.push(GuardEvent::SignalOutcome(pid, outcome.clone()));
        if let Some(result) = outcome {
            result?;
        }
    }
    let mut last_status = None;
    let mut seen = Vec::new();
    loop {
        let status = match process.status {
            Some(status) => Ok(Some(status)),
            None => process
                .child
                .try_wait()
                .map_err(|e| format!("cannot reap owned pid {pid}: {e}")),
        };
        if last_status.as_ref() != Some(&status) {
            events.push(GuardEvent::ChildStatus(pid, status.clone()));
            last_status = Some(status.clone());
        }
        process.status = status?;
        // Once reaped, never signal that numeric group again. A reused group can only cause retention, and a
        // group not yet proved absent stays pending: it is only probed again, within this same deadline.
        if let Some(proof) = guard_observation_round(
            process,
            probe_errno,
            events,
            deadline,
            script.as_deref_mut(),
            &mut seen,
        )? {
            return Ok(proof);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}
