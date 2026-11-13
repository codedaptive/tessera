//! Worktree seeding (the fork's `worktree-lifecycle/seed.ts`, its copy half): give a git worktree with no index a copy
//! of the index of its nearest indexed sibling worktree, to be caught up by the builder's catch-up sync.
