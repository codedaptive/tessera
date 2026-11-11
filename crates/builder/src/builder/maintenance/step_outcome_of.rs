//! `step_outcome_of`: the maintenance step outcome of one TRUNCATE checkpoint attempt.

use super::StepOutcome;
use ::store::TruncateOutcome;

/// Follows the fork's reading of a TRUNCATE checkpoint (codegraph-ours 4fdda779, `src/db/wal-valve.ts:276-277` and
/// `runWalHeal` at `src/db/index.ts:804-806`): a result row means the checkpoint ran, even when busy, and is logged;
/// no result means it did not run, is not logged, and the next pass retries. So `Refused` is a `Failed` step, which
/// the window records and moves past (server spec item 18), and the next window retries it.
pub(super) fn step_outcome_of(outcome: TruncateOutcome) -> StepOutcome {
    match outcome {
        TruncateOutcome::Checkpointed => StepOutcome::Done("TRUNCATE checkpoint ran".into()),
        TruncateOutcome::Refused => {
            StepOutcome::Failed("the store refused the TRUNCATE checkpoint; the next window retries".into())
        }
    }
}
