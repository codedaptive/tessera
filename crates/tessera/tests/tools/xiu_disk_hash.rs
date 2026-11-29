use ::shared::test_support::TempDir;
use ::tool_support::handlers::xiu::disk_hash;

#[test]
fn zit_disk_hash() {
    let dir = TempDir::new("xiu-disk-hash");
    let cases: &[(&str, Option<&[u8]>, Option<&str>)] = &[
        (
            "abc",
            Some(b"abc"),
            Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
        ),
        (
            "empty",
            Some(b""),
            Some("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
        ),
        (
            "non-utf8",
            Some(&[0xff, 0xfe, b'a']),
            Some("c95a4fead577ca197f1094206aeb3263c8b553f5c4e89a00354f1db980c49657"),
        ),
        ("missing", None, None),
    ];
    for &(name, bytes, expected) in cases {
        let path = dir.join(name);
        if let Some(bytes) = bytes {
            std::fs::write(&path, bytes).unwrap();
        }
        let result = disk_hash(&path);
        match expected {
            Some(hash) => assert_eq!(
                result.unwrap_or_else(|error| panic!("{name}: {error}")),
                hash,
                "{name}"
            ),
            None => assert!(result.is_err(), "{name}"),
        }
    }
}
