// Build script: compiles the five grammars the kernel vendors as C (kernel/grammars/<name>/parser.c and scanner.c).
// It is kernel/build.rs without its napi line (the Node layer) and with the paths moved under kernel/; the flags
// per grammar are upstream's. Why each grammar is vendored, and the sha of each source, is in kernel/build.rs.
// The root build script runs from the crate root, so every path below starts with kernel/.

/// One vendored grammar: its folder name under kernel/grammars/, and the flags that differ from the common set.
struct Grammar {
    name: &'static str,
    /// Compile as C11 (swift's own bindings do).
    c11: bool,
    /// Silence unused-function warnings (dart's scanner has some).
    quiet_unused_function: bool,
}

const GRAMMARS: [Grammar; 5] = [
    Grammar {
        name: "kotlin",
        c11: false,
        quiet_unused_function: false,
    },
    Grammar {
        name: "lua",
        c11: false,
        quiet_unused_function: false,
    },
    Grammar {
        name: "scala",
        c11: false,
        quiet_unused_function: false,
    },
    Grammar {
        name: "dart",
        c11: false,
        quiet_unused_function: true,
    },
    Grammar {
        name: "swift",
        c11: true,
        quiet_unused_function: false,
    },
];

fn compile(grammar: &Grammar) {
    let dir = format!("kernel/grammars/{}", grammar.name);
    let mut build = cc::Build::new();
    if grammar.c11 {
        build.std("c11");
    }
    build.include(&dir);
    build.file(format!("{dir}/parser.c"));
    build.file(format!("{dir}/scanner.c"));
    build.flag_if_supported("-Wno-unused-parameter");
    build.flag_if_supported("-Wno-unused-but-set-variable");
    build.flag_if_supported("-Wno-trigraphs");
    if grammar.quiet_unused_function {
        build.flag_if_supported("-Wno-unused-function");
    }
    if build.get_compiler().is_like_msvc() {
        build.flag("-utf-8");
    }
    build.compile(&format!("tree-sitter-{}", grammar.name));
    println!("cargo:rerun-if-changed={dir}");
}

/// The Moot Kit repositories this build links, as R-19 asks for the maintenance window's release check (server spec
/// 17, step 5). Each Kit is a path dependency in Cargo.toml under `<repo>/packages/kits/`. The repository root is the
/// path up to `/packages/`, and the release is that checkout's newest `v*` tag (`git describe`), or `unknown` when git
/// gives none. The result is `TESSERA_KIT_REPOS`, read with `env!`: entries `name|release|path` joined by `;`, one per
/// repository, in Cargo.toml order.
fn record_kit_repos() {
    println!("cargo:rerun-if-changed=Cargo.toml");
    let manifest = std::fs::read_to_string("Cargo.toml").expect("read Cargo.toml");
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
    for grammar in &GRAMMARS {
        compile(grammar);
    }
    record_kit_repos();
    println!("cargo:rerun-if-changed=build.rs");
}
