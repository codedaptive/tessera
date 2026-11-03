//! Observe a lookup's own exit and collect its small output without running teardown before the assertions.
use std::io::{self, Read};
use std::path::Path;
use std::process::Output;
use std::time::{Duration, Instant};

use super::{guard_group_absent, guard_registry};

pub fn guard_output(root: &Path, pid: u32) -> Result<Output, String> {
    let mut fixtures = guard_registry().lock().unwrap_or_else(|e| e.into_inner());
    let fixture = fixtures
        .get_mut(root)
        .ok_or("fixture has no creation record")?;
    let process = fixture
        .processes
        .iter_mut()
        .find(|p| p.child.id() == pid)
        .ok_or("lookup has no creation-owned Child")?;
    let deadline = Instant::now() + natural_collection_allowance();
    loop {
        process.status = process.child.try_wait().map_err(|e| e.to_string())?;
        if process.status.is_some() && guard_group_absent(&mut fixture.commands, pid, deadline)? {
            break;
        }
        if Instant::now() >= deadline {
            return Err(format!(
                "lookup {pid} did not finish within its observation bound"
            ));
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    if let Some(mut pipe) = process.child.stdout.take() {
        pipe.read_to_end(&mut stdout).map_err(|e| e.to_string())?;
    }
    if let Some(mut pipe) = process.child.stderr.take() {
        pipe.read_to_end(&mut stderr).map_err(|e| e.to_string())?;
    }
    Ok(Output {
        status: process
            .status
            .ok_or_else(|| io::Error::other("lookup exit was not observed").to_string())?,
        stdout,
        stderr,
    })
}

/// Observation allowance for natural lookup exit and non-signalling `kill -0` group probes, before output reads.
/// This hang guard matches the 20 s stop budget: loaded-host wrapper exit and group observation can exceed one
/// production `ps` child's 2 s cap. It changes neither production nor post-signal teardown budgets.
fn natural_collection_allowance() -> Duration {
    Duration::from_secs(20)
}

#[cfg(test)]
#[path = "guard_output_tests.rs"]
mod guard_output_tests;
