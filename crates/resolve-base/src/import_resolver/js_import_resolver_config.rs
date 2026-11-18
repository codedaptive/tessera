//! `JsImportResolver::config`.

use super::js_import_resolver::JsImportResolver;
use crate::project_config::ProjectConfig;

impl JsImportResolver {
    /// The run's project configuration the resolver reads through: the one its import resolution loads, so a caller
    /// that also needs the configuration reads it once per run with the resolver.
    pub fn config(&self) -> &ProjectConfig {
        &self.cfg
    }
}
