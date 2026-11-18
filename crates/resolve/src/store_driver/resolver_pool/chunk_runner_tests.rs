use super::chunk_runner::ChunkRunner;
use super::pool_test_support::{output, reference};
use super::ChunkOut;
use ::shared::UnresolvedReference;
use std::cell::RefCell;

/// Ticks one per reference and keeps the ids it is told to forget.
#[derive(Default)]
struct Counting { forgotten: RefCell<Vec<String>> }
impl ChunkRunner for Counting {
    fn run(&self, refs: &[UnresolvedReference], tick: &mut dyn FnMut(usize)) -> Result<ChunkOut, String> {
        refs.iter().for_each(|_| tick(1));
        Ok(output(refs))
    }
    fn forget_supertypes(&self, ids: &[String]) {
        self.forgotten.borrow_mut().extend_from_slice(ids);
    }
}

#[test]
fn a_runner_behind_dyn_reports_ticks_to_the_callers_closure_and_takes_forget_ids() {
    let counting = Counting::default();
    let runner: &dyn ChunkRunner = &counting;
    let mut ticks = Vec::new();
    let out = runner.run(&[reference("a"), reference("b")], &mut |n| ticks.push(n)).unwrap();
    assert_eq!(ticks, [1, 1]);
    assert_eq!(out.result.stats.total, 2);
    runner.forget_supertypes(&["Child".into(), "Other".into()]);
    assert_eq!(*counting.forgotten.borrow(), ["Child", "Other"]);
}
