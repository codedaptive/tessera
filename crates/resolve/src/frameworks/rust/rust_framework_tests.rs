use super::RustFramework;
use ::resolve_base::context::MemoryContext;
use crate::frameworks::FrameworkResolver;
use ::shared::Language;

#[test]
fn root_manifest_is_the_only_detection_probe() {
    let rust = RustFramework;
    assert_eq!(rust.name(), "rust");
    assert_eq!(rust.languages(), Some([Language::Rust].as_slice()));
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("member/Cargo.toml", "");
    assert_eq!(rust.detect(&ctx), Ok(false));
    ctx.add_disk_file("Cargo.toml", "");
    assert_eq!(rust.detect(&ctx), Ok(true));
}
