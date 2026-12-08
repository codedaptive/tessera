//! `parse_kit_repos`: the build's recorded Moot Kit repositories.

use super::KitRepo;

/// Parses `TESSERA_KIT_REPOS`: `name|release|path` entries joined by `;`, as `record_kit_repos` in
/// crates/builder-process/build.rs writes them. An empty record has no repositories. Each malformed entry is kept as
/// an error naming it, so it cannot hide checks of later entries.
pub fn parse_kit_repos(env: &str) -> Vec<Result<KitRepo, String>> {
    if env.is_empty() {
        return Vec::new();
    }
    env.split(';')
        .map(|entry| match entry.split('|').collect::<Vec<_>>().as_slice() {
            [name, release, path] if !name.is_empty() && !release.is_empty() && !path.is_empty() => Ok(KitRepo {
                name: (*name).to_string(),
                release: (*release).to_string(),
                path: (*path).into(),
            }),
            _ => Err(format!("invalid Kit repository entry: {entry}")),
        })
        .collect()
}
