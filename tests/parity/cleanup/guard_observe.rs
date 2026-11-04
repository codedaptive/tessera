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
    deadline: &mut Option<Instant>,
    guard: Duration,
    mut script: Option<&mut GuardObservationController>,
) -> Result<GuardProbeProof, String> {
    let pid = process.child.id();
    // An unreaped leader retains its PID, preventing reuse as a new group ID while descendants are signalled.
    // An opted-in leader reaped on exit skips signalling; teardown must still prove group absence.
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
                // Kill shell completion has its own S-34 hang guard, not the fixture's observation allowance.
                Instant::now() + Duration::from_secs(20),
            )),
            GuardSignal::ClaimSuccess => None,
        };
        events.push(GuardEvent::SignalOutcome(pid, outcome.clone()));
        if matches!(signal, GuardSignal::Kill) {
            // Start the shared observation deadline after the first kill shell returns; later kills never refresh it.
            // A shell error is returned below rather than treated as proof that a signal was delivered.
            deadline.get_or_insert_with(|| Instant::now() + guard);
        }
        if let Some(result) = outcome {
            result?;
        }
    }
    // A reaped leader sends no kill: its local guard must not spend a later group's shared observation budget.
    let deadline = deadline.unwrap_or_else(|| Instant::now() + guard);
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
