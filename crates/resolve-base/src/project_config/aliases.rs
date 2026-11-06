//! `ProjectConfig::aliases`: the root tsconfig or jsconfig aliases.

use super::project_config::ProjectConfig;
use crate::context::ResolutionContext;
use crate::path_aliases::load_project_aliases;
use crate::path_aliases::AliasMap;

impl ProjectConfig {
    /// The project root's aliases, or `None` when its config declares neither `paths` nor `baseUrl`.
    pub fn aliases(&self, ctx: &dyn ResolutionContext) -> Option<&AliasMap> {
        self.root_aliases
            .get_or_init(|| load_project_aliases(ctx, ""))
            .as_ref()
    }
}
