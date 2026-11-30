//! The declaration reading keeps the capture as written beside the normalized type and its line (fork
//! name-matcher.ts:23614-23621), for Go as for the other pattern languages.

use super::go_receiver_fixture::{go_receiver_project, go_ref, RUN_LINE};
use super::infer_local_receiver_reading::infer_local_receiver_reading;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

#[test]
fn zut_infer_local_receiver_reading() {
    let go = go_receiver_project();
    let mut ts = MemoryContext::default();
    ts.add_file("use.ts", "let x: Old;\nconst x = new foo.Bar();\nx.go();");
    let ts_ref = uref("f", "x.go", EdgeKind::Calls.into(), "use.ts", Language::Typescript, 3);
    let go_ref = go_ref("lg.Save", EdgeKind::Calls.into(), RUN_LINE);
    let rows = [
        ("a dotted JS constructor", infer_local_receiver_reading("x", &ts_ref, &ts), Some(("Bar", 2, "foo.Bar"))),
        ("a Go package-level var", infer_local_receiver_reading("lg", &go_ref, &go), Some(("Store", 11, "store.Store"))),
        ("a Go name nothing declares", infer_local_receiver_reading("nobody", &go_ref, &go), None),
    ];
    for (label, got, want) in rows {
        let got = got.as_ref().map(|(name, line, raw)| (name.as_str(), *line, raw.as_str()));
        assert_eq!(got, want, "{label}");
    }
}
