use super::printed_files::printed_files;

#[test]
fn printed_files_keeps_files_printed_at_a_path_boundary() {
    let text = "**Search Results (2 found)**\n\n**b** (function)\nsrc/b.rs:12\n\n**a** (function)\nsrc/a.rs\n\n\
                - c (function) - lib/src/c.rs:4\n**d** (function) — src/d.rs";
    let rows: [(&str, &[&str], &[&str]); 6] = [
        ("a kept file", &["src/a.rs"], &["src/a.rs"]),
        ("a file absent from the text", &["src/zz.rs"], &[]),
        ("a path only inside a longer path", &["src/c.rs"], &[]),
        ("a path followed by :12", &["src/b.rs"], &["src/b.rs"]),
        ("order kept", &["src/d.rs", "src/b.rs", "src/a.rs"], &["src/d.rs", "src/b.rs", "src/a.rs"]),
        ("repeats kept as given", &["src/a.rs", "src/zz.rs", "src/a.rs"], &["src/a.rs", "src/a.rs"]),
    ];
    for (case, files, expected) in rows {
        let files: Vec<String> = files.iter().map(|f| f.to_string()).collect();
        assert_eq!(printed_files(text, &files), expected, "{case}");
    }
}
