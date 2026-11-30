//! `GoTypes`: the Go types the go-implements pass matches and the memos it reads them through (fork 4fdda779,
//! callback-synthesizer.ts:1132-1415, the locals of `goImplementsEdges`).

use std::cell::{OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

use super::go_types_outside::GoOutside;
use super::go_types_own_methods::GoOwnMethods;
use crate::synthesis::SynthesisGraph;

/// Each method by its `go_method_key` → the `params/results` arities of its declarations; `None` when one of their
/// signatures does not read, so the name rules nothing out.
pub(super) type GoArities = HashMap<String, Option<HashSet<String>>>;

/// Each method by its `go_method_key` → the types of each of its declarations (`go_method_types`); `None` when one
/// does not read or a standard-library embedding brings the method.
pub(super) type GoMethodTypesByName = HashMap<String, Option<Vec<Vec<Option<String>>>>>;

/// One go-implements run's view of the Go types: the implementers (structs and defined types) and interfaces in
/// file, line and id order, the types each embeds, what each embeds from outside the index, and
/// memos of what is derived from them per type id.
pub(super) struct GoTypes<'a> {
    pub(super) graph: &'a dyn SynthesisGraph,
    pub(super) ctx: &'a dyn ResolutionContext,
    pub(super) implementers: Vec<Node>,
    pub(super) interfaces: Vec<Node>,
    pub(super) embeds: HashMap<String, Vec<String>>,
    pub(super) outside: HashMap<String, GoOutside>,
    pub(super) own: RefCell<HashMap<String, Rc<GoOwnMethods>>>,
    pub(super) arities: RefCell<HashMap<String, Rc<GoArities>>>,
    pub(super) types: RefCell<HashMap<String, Rc<GoMethodTypesByName>>>,
    pub(super) aliases: OnceCell<HashSet<String>>,
    pub(super) parameters: RefCell<HashMap<String, Rc<Vec<String>>>>,
}
