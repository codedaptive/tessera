//! Validate creation ownership before any signal; observe every owned group before allowing fixture release.
use std::time::{Duration, Instant};

use super::{guard_observe, guard_reap_commands, GuardFixture, GuardSignal};

pub fn guard_stop(fixture: &mut GuardFixture) -> Result<(), String> {
    if !fixture.unowned.is_empty() {
        return Err(format!(
            "no creation ownership for pid(s) {:?}; no signals sent",
            fixture.unowned
        ));
    }
    for process in &fixture.processes {
        if process.expected != process.child.id() {
            return Err(format!(
                "creation identity mismatch for pid {}; owned Child is {}; no signals sent",
                process.expected,
                process.child.id()
            ));
        }
    }
    // Keep failure injection short; real teardown shares one two-second observation deadline across the fixture.
    let allowance = match fixture.signal {
        GuardSignal::Kill => Duration::from_secs(2),
        GuardSignal::ClaimSuccess => Duration::from_millis(100),
    };
    let deadline = Instant::now() + allowance;
    guard_reap_commands(&mut fixture.commands, deadline)?;
    for process in &mut fixture.processes {
        guard_observe(
            process,
            &mut fixture.commands,
            fixture.signal,
            &mut fixture.events,
            deadline,
        )?;
    }
    Ok(())
}
