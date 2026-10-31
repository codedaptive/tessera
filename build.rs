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

fn main() {
    for grammar in &GRAMMARS {
        compile(grammar);
    }
    println!("cargo:rerun-if-changed=build.rs");
}
