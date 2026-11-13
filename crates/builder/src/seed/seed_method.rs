//! `SeedMethod`: how a seed copied the source's index.

/// `Clone`: an APFS clone (`cp -c`), sharing the source's blocks. `Copy`: a full byte copy. The fork's third
/// method, `backup` (SQLite's online backup, seed.ts:537-555), is not here: the store has no backup call, so a
/// seed that cannot fence its source fails with `SourceBusy` instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeedMethod {
    Clone,
    Copy,
}
