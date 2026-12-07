//! `RubyMemo`: what Ruby's scope reading works out, kept for whoever holds the memo.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use super::ruby_mixins::RubyMixins;
use ::shared::Node;

/// The fork's per-context memos of Ruby's scope reading (`name-matcher.ts` at 4fdda779): each answer is worked out
/// once per memo. The resolver keeps one in its `ExactNameMemo`; the exact-name filter and the member-call strategies
/// read it. The Ruby step of `resolve_method_on_type`, which has none in reach, makes one per call.
#[derive(Debug, Default)]
pub(crate) struct RubyMemo {
    /// `RUBY_MIXINS` (`name-matcher.ts:8904`): a class or module declaration's mixins, by node id.
    pub(super) mixins: Mutex<HashMap<String, Arc<RubyMixins>>>,
    /// `RUBY_ANCESTRY` (`8852`): a qualified name's ancestry, keyed by the name and whether it is an instance's.
    pub(super) ancestry: Mutex<HashMap<(String, bool), Arc<[String]>>>,
    /// `RUBY_METHOD_OWNERS` (`8996`): per method name, the Ruby methods of that name by owner.
    pub(super) method_owners: Mutex<HashMap<String, Arc<HashMap<String, Vec<Node>>>>>,
    /// `RUBY_FILE_SCOPES` (`9024`): per file, its classes and modules, smallest span first.
    pub(super) file_scopes: Mutex<HashMap<String, Arc<[Node]>>>,
}
