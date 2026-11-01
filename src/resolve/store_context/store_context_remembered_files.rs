//! `StoreContext::remembered_files`: the indexed files, read from the store once per context.

use std::collections::HashSet;

use super::StoreContext;

impl StoreContext<'_> {
    /// `answer` over the indexed files (sorted, and as a set) when the context remembers them
    /// (`MemoBounds::all_files`): read from the store on the first call, a memo hit for `method` after. `None` when
    /// it does not remember them, so the caller reads the store itself. A failed read answers over no files, its
    /// error kept for `take_error`, and is not remembered.
    pub(super) fn remembered_files<T>(
        &self,
        method: &'static str,
        answer: impl FnOnce(&(Vec<String>, HashSet<String>)) -> T,
    ) -> Option<T> {
        let mut memo = self.memo.lock().ok()?;
        if !memo.keep_files {
            return None;
        }
        if let Some(files) = &memo.files {
            self.memo_hit(method);
            return Some(answer(files));
        }
        let records = match self.read("all_files", || self.store.all_files()) {
            Ok(records) => records,
            Err(err) => return Some(answer(&self.keep(Err(err)))),
        };
        let list: Vec<String> = records.into_iter().map(|f| f.path).collect();
        let set = list.iter().cloned().collect();
        Some(answer(memo.files.insert((list, set))))
    }
}
