//! `sqlite_code_name`: primary codes by their low byte.

use super::sqlite_code_name::sqlite_code_name;

#[test]
fn names_the_primary_code_of_an_extended_one() {
    assert_eq!(sqlite_code_name(14), "SQLITE_CANTOPEN");
    assert_eq!(sqlite_code_name(526), "SQLITE_CANTOPEN");
    assert_eq!(sqlite_code_name(3850), "SQLITE_IOERR");
    assert_eq!(sqlite_code_name(0), "SQLITE_OK");
    assert_eq!(sqlite_code_name(26), "SQLITE_NOTADB");
}

#[test]
fn a_code_past_notadb_is_named_by_its_number() {
    assert_eq!(sqlite_code_name(27), "SQLite error 27");
    assert_eq!(sqlite_code_name(283), "SQLite error 283");
}
