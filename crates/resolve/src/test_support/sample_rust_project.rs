//! The sample Rust crate most of the Rust module and use tests read.

use super::rust_project::rust_project;
use ::resolve_base::context::MemoryContext;

/// The sample crate `app`: modules in files and inline, a private module, an enum's variants, a glob re-export of an
/// inline module, a dependency from outside the project, and a caller that `use`s them (one `use` in a function's body).
pub(crate) fn sample_rust_project() -> MemoryContext {
    rust_project(&[
        ("Cargo.toml", "[package]\nname = \"app\"\n\n[dependencies]\nexternal = \"1\"\n"),
        ("src/lib.rs", "pub mod util;\npub mod models;\nmod hidden;\npub mod re;\npub mod caller;\npub use util::take as root_take;\n"),
        ("src/util.rs", "pub fn take() {}\nfn private_helper() {}\npub mod inner {\n    pub fn deep() {}\n}\n"),
        ("src/models.rs", "pub enum Mode { Fast, Slow }\npub struct Other;\n"),
        ("src/hidden.rs", "pub fn secret() {}\n"),
        ("src/re.rs", "mod imp { pub fn lone() {} }\npub use imp::*;\npub use crate::util::take;\n"),
        (
            "src/caller.rs",
            "use crate::util::take;\nuse std::fs;\nuse external::Thing;\nuse crate::models::Mode::Fast;\nuse crate::re::*;\npub fn f() {\n    use crate::util::inner::deep;\n    take();\n    deep();\n}\n",
        ),
    ])
}
