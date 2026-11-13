//! `ExportMemo`: the fork's `exports` map (4fdda779 callback-synthesizer.ts:2590-2592).

use std::cell::RefCell;
use std::collections::HashMap;

use ::shared::Node;

/// The component each (module, export) renders, for the whole pass.
pub(super) type ExportMemo = RefCell<HashMap<(String, String), Option<Node>>>;
