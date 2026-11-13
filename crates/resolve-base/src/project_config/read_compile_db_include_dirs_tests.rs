//! Pure compilation database include-directory parsing.

use super::read_compile_db_include_dirs::read_compile_db_include_dirs;
use std::path::Path;

// import-resolver.ts:1740-1778
#[test]
fn attached_i_is_relative_to_the_entry_directory() {
    let json = r#"[{"directory":"/project/build","arguments":["cc","-I../include"]}]"#;
    assert_eq!(read_compile_db_include_dirs(json, Path::new("/project")), Some(vec!["include".into()]));
}

// import-resolver.ts:1755-1778
#[test]
fn separated_i_and_isystem_flags_are_read() {
    let json = r#"[{"directory":"/project/build","arguments":["cc","-I","../inc","-isystem","../vendor"]}]"#;
    assert_eq!(read_compile_db_include_dirs(json, Path::new("/project")), Some(vec!["inc".into(), "vendor".into()]));
}

// import-resolver.ts:1751-1755
#[test]
fn arguments_take_precedence_over_command() {
    let json = r#"[{"directory":"/project","arguments":["cc","-Iactual"],"command":"cc -Iignored"}]"#;
    assert_eq!(read_compile_db_include_dirs(json, Path::new("/project")), Some(vec!["actual".into()]));
}

// import-resolver.ts:1753-1755,1788-1822
#[test]
fn command_parses_quoted_include_directory() {
    let json = r#"[{"directory":"/project/build","command":"cc -I \"../header files\""}]"#;
    assert_eq!(read_compile_db_include_dirs(json, Path::new("/project")), Some(vec!["header files".into()]));
}

// import-resolver.ts:1753,1767-1777
#[test]
fn absent_directory_defaults_to_project_root() {
    let json = r#"[{"arguments":["cc","-Iinclude"]}]"#;
    assert_eq!(read_compile_db_include_dirs(json, Path::new("/project")), Some(vec!["include".into()]));
}

// import-resolver.ts:1767-1777
#[test]
fn outside_system_and_root_itself_are_dropped() {
    let json = r#"[{"directory":"/project/build","arguments":["cc","-I../../outside","-isystem","/usr/include","-I..","-I../inside"]}]"#;
    assert_eq!(read_compile_db_include_dirs(json, Path::new("/project")), Some(vec!["inside".into()]));
}

// import-resolver.ts:1751-1782
#[test]
fn directories_keep_first_occurrence_order_across_entries() {
    let json = r#"[{"directory":"/project","arguments":["cc","-Izeta","-Ialpha","-Izeta"]},{"directory":"/project/build","arguments":["cc","-I../alpha","-I../last"]}]"#;
    assert_eq!(read_compile_db_include_dirs(json, Path::new("/project")), Some(vec!["zeta".into(), "alpha".into(), "last".into()]));
}

// import-resolver.ts:1742-1749,1783-1785
#[test]
fn malformed_json_returns_none() {
    assert_eq!(read_compile_db_include_dirs("[{", Path::new("/project")), None);
}

// import-resolver.ts:1742-1749
#[test]
fn non_array_json_returns_none() {
    assert_eq!(read_compile_db_include_dirs("{}", Path::new("/project")), None);
}
