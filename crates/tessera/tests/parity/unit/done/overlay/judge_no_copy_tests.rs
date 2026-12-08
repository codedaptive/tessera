use crate::done::overlay::{judge_no_copy, StateFile};

fn file(name: &str, sha256: &str) -> StateFile {
    StateFile { name: name.into(), size: 10, sha256: sha256.into() }
}

#[test]
fn zut_judge_no_copy() {
    let base = [file(".gitignore", "g0"), file("tessera.db", "b1"), file("tessera-search.db", "s1")];
    for (case, overlay, kind, pass, evidence) in [
        ("its own db, kind overlay", vec![file("tessera.db", "o1")], "overlay", true,
            "overlay state [tessera.db], layer_kind \"overlay\"; copies of a base file []; search sidecars []"),
        ("a base file's content under another name", vec![file("tessera.db", "o1"), file("copy.db", "b1")], "overlay",
            false, "overlay state [tessera.db, copy.db], layer_kind \"overlay\"; copies of a base file [copy.db]; \
                    search sidecars []"),
        ("a search sidecar of its own", vec![file("tessera.db", "o1"), file("tessera-search-delta.db", "o2")],
            "overlay", false, "overlay state [tessera.db, tessera-search-delta.db], layer_kind \"overlay\"; copies of a \
                               base file []; search sidecars [tessera-search-delta.db]"),
        ("a db that is not an overlay", vec![file("tessera.db", "o1")], "", false,
            "overlay state [tessera.db], layer_kind \"\"; copies of a base file []; search sidecars []"),
    ] {
        let got = judge_no_copy(&base, &overlay, kind);
        assert_eq!((got.id.as_str(), got.pass, got.evidence.as_str()), ("6a1", pass, evidence), "{case}");
        assert_eq!((got.owner.as_str(), got.site.as_str()), ("sync", "crates/index/src/overlay/build_overlay.rs:31"), "{case}");
    }
}
