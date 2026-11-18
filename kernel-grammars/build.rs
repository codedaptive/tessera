// Build script: compiles the five grammars the kernel vendors as C (../kernel/grammars/<name>/parser.c and
// scanner.c), and the grammars of the languages the kernel lacks, vendored in this crate (grammars/<name>/, or, kept
// in upstream's layout, grammars/cfml/<name>/src/ for the cfml family and grammars/arkts/src/ for arkts; S-113, S-163
// and S-190). Those for cobol and vbnet are generated from upstream with the fork's patch applied (grammars/<name>/).
// For the kernel's five it is kernel/build.rs without its napi line (the Node layer), with the paths moved to this
// crate beside kernel/; the flags per grammar are upstream's, and why each is vendored, with the sha of each source,
// is in kernel/build.rs. The others' sources, pins and shas are in grammars/SOURCES. Cargo runs this script from this
// crate's folder, so every path below is relative to it.

/// One vendored grammar: its name, the folder holding its parser.c, whether it has a scanner.c, and the flags that
/// differ from the common set.
struct Grammar {
    name: &'static str,
    dir: &'static str,
    scanner: bool,
    /// Compile as C11 (swift's, tree-sitter-cfml's and tree-sitter-arkts's own bindings do, and the binding
    /// tree-sitter-cli 0.25 generates for vbnet).
    c11: bool,
    /// Silence unused-function warnings (dart's scanner has some).
    quiet_unused_function: bool,
}

const GRAMMARS: [Grammar; 14] = [
    // The kernel's five (R-20).
    Grammar { name: "kotlin", dir: "../kernel/grammars/kotlin", scanner: true, c11: false, quiet_unused_function: false },
    Grammar { name: "lua", dir: "../kernel/grammars/lua", scanner: true, c11: false, quiet_unused_function: false },
    Grammar { name: "scala", dir: "../kernel/grammars/scala", scanner: true, c11: false, quiet_unused_function: false },
    Grammar { name: "dart", dir: "../kernel/grammars/dart", scanner: true, c11: false, quiet_unused_function: true },
    Grammar { name: "swift", dir: "../kernel/grammars/swift", scanner: true, c11: true, quiet_unused_function: false },
    // The languages the kernel lacks (S-113, S-163 and S-190; pins in grammars/SOURCES). Solidity and objc have no
    // scanner at their pins; the cfml family and arkts are compiled as C11, as upstream does, and vbnet as C11, as the
    // binding tree-sitter-cli 0.25 generates does. Cobol and vbnet are built from upstream with the fork's patch
    // applied and parser.c generated.
    Grammar { name: "terraform", dir: "grammars/terraform", scanner: true, c11: false, quiet_unused_function: false },
    Grammar { name: "solidity", dir: "grammars/solidity", scanner: false, c11: false, quiet_unused_function: false },
    Grammar { name: "objc", dir: "grammars/objc", scanner: false, c11: false, quiet_unused_function: false },
    Grammar { name: "cfml", dir: "grammars/cfml/cfml/src", scanner: true, c11: true, quiet_unused_function: false },
    Grammar { name: "cfscript", dir: "grammars/cfml/cfscript/src", scanner: true, c11: true, quiet_unused_function: false },
    Grammar { name: "cfquery", dir: "grammars/cfml/cfquery/src", scanner: true, c11: true, quiet_unused_function: false },
    Grammar { name: "cobol", dir: "grammars/cobol", scanner: true, c11: false, quiet_unused_function: false },
    Grammar { name: "vbnet", dir: "grammars/vbnet", scanner: true, c11: true, quiet_unused_function: false },
    Grammar { name: "arkts", dir: "grammars/arkts/src", scanner: true, c11: true, quiet_unused_function: false },
];

fn compile(grammar: &Grammar) {
    let dir = grammar.dir;
    let mut build = cc::Build::new();
    if grammar.c11 {
        build.std("c11");
    }
    build.include(dir);
    build.file(format!("{dir}/parser.c"));
    if grammar.scanner {
        build.file(format!("{dir}/scanner.c"));
    }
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
    // Scanners that include a header outside their grammar's watched dir: the cfml and cfquery scanners include
    // ../../common/scanner.h, and the arkts scanner ../common/scanner.h.
    println!("cargo:rerun-if-changed=grammars/cfml/common");
    println!("cargo:rerun-if-changed=grammars/arkts/common");
    println!("cargo:rerun-if-changed=build.rs");
}
