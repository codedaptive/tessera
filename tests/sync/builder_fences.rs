use serde_json::json;
use tessera::sync::BuilderRequest;

use crate::builder_service_support::in_process;
use crate::support::{temp_tree, write};

// Fork protocol.ts:28-37; fences.ts:45-50.
#[test]
fn fence_wire_preserves_absent_and_null_kind_and_request_ids() {
    let absent = BuilderRequest::from_line("{\"id\":1,\"op\":\"fence\",\"root\":\"/r\"}\n").unwrap();
    let null = BuilderRequest::from_line("{\"id\":2,\"op\":\"fence\",\"root\":\"/r\",\"kind\":null}\n").unwrap();
    assert_eq!(absent, BuilderRequest::Fence { id: 1, root: "/r".into(), kind: None });
    assert_eq!(null, BuilderRequest::Fence { id: 2, root: "/r".into(), kind: Some(json!(null)) });
    assert_eq!(serde_json::to_value(&absent).unwrap(), json!({"id":1,"op":"fence","root":"/r"}));
    assert_eq!(serde_json::to_value(&null).unwrap(), json!({"id":2,"op":"fence","root":"/r","kind":null}));
    for (line, id) in [("{\"id\":3,\"op\":\"drain\",\"root\":\"/r\"}\n", 3), ("{\"id\":4,\"op\":\"unfence\",\"root\":\"/r\"}\n", 4)] {
        assert_eq!(BuilderRequest::from_line(line).unwrap().id(), id);
    }
}

// Fork service.ts:121-126; protocol.ts:28-37; fences.ts:134-145, 161-171.
#[test]
fn fence_wire_round_trip_drains_and_unfences() {
    let tree = temp_tree("fence-wire");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let root = repo.to_string_lossy().into_owned();
    let (mut wire, _, serving) = in_process(&tree.root.join("state"));
    assert_eq!(wire.request("fence", json!({"root": root}))["ok"], true);
    assert!(repo.join(".codegraph/rebuild.pid").exists());
    assert_eq!(wire.request("drain", json!({"root": root}))["ok"], true);
    assert_eq!(wire.request("unfence", json!({"root": root}))["ok"], true);
    assert!(!repo.join(".codegraph/rebuild.pid").exists());
    wire.close();
    serving.join().unwrap();
}

// Fork service.ts:121-126, fences.ts:45-50, cli-jobs.ts:202-205.
#[test]
fn fence_wire_refuses_null_kind_and_relative_roots_with_error_name() {
    let tree = temp_tree("fence-wire-errors");
    let (mut wire, _, serving) = in_process(&tree.root.join("state"));
    let reply = wire.request("fence", json!({"root": tree.root, "kind": null}));
    assert_eq!(reply["ok"], false);
    assert_eq!(reply["error"], "unknown fence kind: null");
    assert_eq!(reply["errorName"], "Error");
    for op in ["fence", "drain", "unfence"] {
        let reply = wire.request(op, json!({"root": "relative", "kind": null}));
        assert_eq!(reply["ok"], false);
        assert_eq!(reply["error"], "the root must be an absolute path: relative");
        assert_eq!(reply["errorName"], "Error");
    }
    wire.close();
    serving.join().unwrap();
}
