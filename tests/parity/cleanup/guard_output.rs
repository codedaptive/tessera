//! Observe a lookup's own exit and collect its small output without running teardown before the assertions. The
//! lookup is never signalled; its group goes through the shared observation round, so an unknown answer stays pending
//! until the deadline. Only collected output moves the lookup's exit proof to completed; the root stays for its owner.
use std::io::Read;
use std::path::Path;
use std::process::Output;
use std::time::{Duration, Instant};

use super::{guard_observation_round, guard_registry, GuardObservationController};

pub fn guard_output(root: &Path, pid: u32) -> Result<Output, String> {
    guard_output_with(root, pid, None)
}

/// `script` selects logical deadline points and probe steps for one collection; the physical deadline still applies.
/// None uses the real kernel and clock.
fn guard_output_with(
    root: &Path,
    pid: u32,
    mut script: Option<&mut GuardObservationController>,
) -> Result<Output, String> {
    let mut fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
    let fixture = fixtures
        .get_mut(root)
        .ok_or("fixture has no creation record")?;
    // Collection can report refusal directly instead of inspecting the off-lock owner's empty placeholder.
    if fixture.in_teardown {
        return Err("lookup collection refused: teardown in progress".to_string());
    }
    let index = fixture
        .processes
        .iter()
        .position(|p| p.child.id() == pid)
        .ok_or("lookup has no creation-owned Child")?;
    let deadline = Instant::now() + natural_collection_allowance();
    let mut seen = Vec::new();
    let proof = loop {
        let process = &mut fixture.processes[index];
        process.status = process.child.try_wait().map_err(|e| e.to_string())?;
        // Without a script this probes the real kernel: a fixture's injected errno applies to its teardown only.
        if let Some(proof) = guard_observation_round(
            process,
            None,
            &mut fixture.events,
            deadline,
            script.as_deref_mut(),
            &mut seen,
        )? {
            break proof;
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    let process = &mut fixture.processes[index];
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    if let Some(mut pipe) = process.child.stdout.take() {
        pipe.read_to_end(&mut stdout).map_err(|e| e.to_string())?;
    }
    if let Some(mut pipe) = process.child.stderr.take() {
        pipe.read_to_end(&mut stderr).map_err(|e| e.to_string())?;
    }
    let output = Output {
        status: proof.status,
        stdout,
        stderr,
    };
    // A failed read above leaves the lookup pending, so its owner's teardown still observes it.
    fixture.completed.push(proof);
    fixture.processes.remove(index);
    Ok(output)
}

/// Observation allowance for natural lookup exit and non-signalling libc group probes, before output reads.
/// This hang guard matches the 20 s stop budget: loaded-host wrapper exit and group observation can exceed one
/// production `ps` child's 2 s cap. It changes neither production nor post-signal teardown budgets.
fn natural_collection_allowance() -> Duration {
    Duration::from_secs(20)
}

#[cfg(test)]
#[path = "guard_output_tests.rs"]
mod guard_output_tests;
