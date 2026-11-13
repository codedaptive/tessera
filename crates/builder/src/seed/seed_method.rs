//! `SeedMethod`: how a seed copied the source's index.

/// `Clone`: an APFS clone (`cp -c`), sharing the source's blocks. `Copy`: a full byte copy. The fork's third
/// method, `backup`, is not here: a seed that cannot fence its source fails with `SourceBusy` instead (the plan's step 14).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeedMethod {
    Clone,
    Copy,
}
