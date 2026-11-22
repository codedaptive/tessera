//! `StoreContext::method`: one counted `ResolutionContext` call, its time counted once.

use std::thread::{self, ThreadId};
use std::time::Instant;

use super::StoreContext;

impl StoreContext<'_> {
    /// Runs the `ResolutionContext` method `name`'s body, counting the call in the profile. Its time is counted only
    /// when called from outside the context's methods; a method called inside another on the same thread adds its
    /// call but no time, so the methods' nanos sum to the time in the context, each nanosecond once.
    pub(super) fn method<T>(&self, name: &'static str, body: impl FnOnce() -> T) -> T {
        let Some(_outermost) = Outermost::enter(self) else {
            let value = body();
            if let Ok(mut profile) = self.profile.lock() {
                profile.methods.entry(name).or_default().calls += 1;
            }
            return value;
        };
        let began = Instant::now();
        let value = body();
        self.add_counts(name, true, began);
        value
    }
}

/// Marks this thread as inside one of the context's methods while it lives, unmarked on drop so a panicking body
/// cannot leave the thread marked.
struct Outermost<'c, 'a> {
    context: &'c StoreContext<'a>,
    thread: ThreadId,
}

impl<'c, 'a> Outermost<'c, 'a> {
    /// The mark, or `None` when this thread is already inside a method of `context`. A poisoned lock counts the
    /// call as outermost, unmarked.
    fn enter(context: &'c StoreContext<'a>) -> Option<Self> {
        let thread = thread::current().id();
        let nested = context.in_method.lock().is_ok_and(|mut threads| !threads.insert(thread));
        // `then`, not `then_some`: a mark built and dropped here would unmark the outer call's thread.
        (!nested).then(|| Outermost { context, thread })
    }
}

impl Drop for Outermost<'_, '_> {
    fn drop(&mut self) {
        if let Ok(mut threads) = self.context.in_method.lock() {
            threads.remove(&self.thread);
        }
    }
}
