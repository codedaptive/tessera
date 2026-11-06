// Build script: records the Moot Kit repositories this build links (R-19). The kernel's five vendored grammars are
// compiled by the kernel-grammars crate (Bob's ruling, 2026-11-04), not here.

/// The Moot Kit repositories this build links, as R-19 asks for the maintenance window's release check (server spec
/// 17, step 5). Each Kit is a path dependency in Cargo.toml under `<repo>/packages/kits/`. The repository root is the
/// path up to `/packages/`, and the release is the nearest `v*` tag reachable from that checkout's HEAD
/// (`git describe --tags --abbrev=0`), or `unknown` when git gives none. The result is `TESSERA_KIT_REPOS`, read with `env!`: entries `name|release|path` joined by `;`, one per
/// repository, in Cargo.toml order.
fn record_kit_repos() {
    println!("cargo:rerun-if-changed=../../Cargo.toml");
    let manifest = std::fs::read_to_string("../../Cargo.toml").expect("read Cargo.toml");
    let mut roots: Vec<String> = Vec::new();
    for line in manifest.lines().filter(|l| !l.trim_start().starts_with('#')) {
        let Some(start) = line.find("path = \"") else { continue };
        let path = &line[start + 8..];
        let Some(kits) = path.find("/packages/kits/") else { continue };
        let root = path[..kits].to_string();
        if !roots.contains(&root) {
            roots.push(root);
        }
    }
    let entries: Vec<String> = roots
        .iter()
        .map(|root| {
            for watched in [".git/HEAD", ".git/packed-refs", ".git/refs/tags"] {
                let file = format!("{root}/{watched}");
                if std::path::Path::new(&file).exists() {
                    println!("cargo:rerun-if-changed={file}");
                }
            }
            let release = std::process::Command::new("git")
                .args(["-C", root, "describe", "--tags", "--abbrev=0", "--match", "v*"])
                .output()
                .ok()
                .filter(|out| out.status.success())
                .and_then(|out| String::from_utf8(out.stdout).ok())
                .map(|text| text.trim().to_string())
                .filter(|text| !text.is_empty())
                .unwrap_or_else(|| "unknown".to_string());
            let name = root.rsplit('/').next().unwrap_or(root);
            format!("{name}|{release}|{root}")
        })
        .collect();
    println!("cargo:rustc-env=TESSERA_KIT_REPOS={}", entries.join(";"));
}

fn main() {
    record_kit_repos();
    println!("cargo:rerun-if-changed=build.rs");
}
