use crate::done::overlay::{read_state_listing, StateFile};

fn file(name: &str, size: u64, sha256: &str) -> StateFile {
    StateFile { name: name.into(), size, sha256: sha256.into() }
}

#[test]
fn zut_read_state_listing() {
    for (case, text, want) in [
        ("two lines, a blank skipped", "tessera.db\t675840\taa11\n\ntessera-search.db\t57344\tbb22\n",
            Ok(vec![file("tessera.db", 675840, "aa11"), file("tessera-search.db", 57344, "bb22")])),
        ("empty text", "", Ok(vec![])),
        ("two fields", "tessera.db\t675840\n", Err("line 1: not three tab-separated fields: \"tessera.db\\t675840\"".into())),
        ("a size that is not a number", "x\t1\ta\ny\tbig\tb\n",
            Err("line 2: size \"big\" is not a number: \"y\\tbig\\tb\"".into())),
    ] {
        assert_eq!(read_state_listing(text), want, "{case}");
    }
}
