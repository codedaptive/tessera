//! `config_file_digest`: the digest of what resolution reads from one module-config file, chosen by its name.

use super::go_mod_module_path::go_mod_module_path;
use super::module_config_digest::module_config_digest;
use super::sha256_prefix::sha256_prefix;

/// The entry for the config at project-relative `rel` holding `text`. A `go.mod` covers its module path alone, `""`
/// when it has no `module` directive, so a `go` version or `require` edit moves nothing; any other file is a tsconfig
/// or jsconfig and covers what `module_config_digest` does (fork 4fdda779 src/resolution/index.ts:313-320,
/// `moduleConfigDigest`).
pub fn config_file_digest(rel: &str, text: &str) -> String {
    if rel.rsplit('/').next() == Some("go.mod") {
        sha256_prefix(&go_mod_module_path(text).unwrap_or_default())
    } else {
        module_config_digest(text)
    }
}
