//! The project registry (the fork's `worktree-lifecycle/project-registry.ts`): one record per root the builder gave an
//! index of its own, under `<state dir>/projects/`, so a later teardown can find it and reclaim only that index.
