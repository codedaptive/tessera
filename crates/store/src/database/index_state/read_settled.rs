//! `read_settled`: run a read between two readings of the layers' stamps, up to `STATE_READ_TRIES` times.

use crate::database::base::store_error::StoreError;
use crate::database::index_state::layer_state::LayerState;
use crate::database::index_state::state_read::StateRead;
use crate::database::index_state::state_read_tries::STATE_READ_TRIES;

/// Up to `STATE_READ_TRIES` times: read `stamps`, run `read`, read `stamps` again. Equal stamps mean no write
/// transaction committed and none of the four keys the stamps read (`LayerState`'s three and the copied-in mark)
/// changed while it read, so its outcome is
/// the answer: `StateRead::Read` with the stamps' layer states, or its error as it
/// is. Stamps that moved are tried again, an error included, since the commit may have caused it. When every try
/// moved: `StateRead::Unsettled` with the last stamps seen, which the caller answers as `cut-short`, naming
/// `STATE_READ_TRIES` (server spec rule 46; `incomplete-index` is for a build or sync that did not finish). PersistenceKit has no read snapshot, so this bracket
/// stands in for one; it takes no writer lock and writes nothing. An error reading the stamps is returned at once.
pub(in crate::database) fn read_settled<T>(
    stamps: impl Fn() -> Result<Vec<(u64, LayerState, bool)>, StoreError>,
    mut read: impl FnMut() -> Result<T, StoreError>,
) -> Result<StateRead<T>, StoreError> {
    let mut last = Vec::new();
    for _ in 0..STATE_READ_TRIES {
        let before = stamps()?;
        let outcome = read();
        let after = stamps()?;
        if before == after {
            return Ok(StateRead::Read {
                value: outcome?,
                states: layer_states(after),
            });
        }
        last = after;
    }
    Ok(StateRead::Unsettled {
        states: layer_states(last),
    })
}

fn layer_states(stamps: Vec<(u64, LayerState, bool)>) -> Vec<LayerState> {
    stamps.into_iter().map(|(_, state, _)| state).collect()
}
