use crate::extract::discover::staged_entries;

#[test]
fn splits_paths_and_spots_gitlinks() {
    let out = "100644 e69d 0\tsrc/a.ts\0160000 abcd 0\tlibs/lib\0100644 e69d 0\t中文.ts\0";
    assert_eq!(staged_entries(out), [("src/a.ts", false), ("libs/lib", true), ("中文.ts", false)]);
    assert!(staged_entries("").is_empty());
}
