use serde_json::json;
use super::BuilderRequest;

// Fork protocol.ts:29-38; fences.ts:45-50.
#[test]
fn fence_request_distinguishes_absent_and_null_kind() {
    let absent = BuilderRequest::Fence { id: 1, root: "/p".into(), kind: None };
    let null = BuilderRequest::Fence { id: 2, root: "/p".into(), kind: Some(json!(null)) };
    let explicit = BuilderRequest::Fence { id: 3, root: "/p".into(), kind: Some(json!("release")) };
    for (request, wire) in [
        (absent, json!({"id":1,"op":"fence","root":"/p"})),
        (null, json!({"id":2,"op":"fence","root":"/p","kind":null})),
        (explicit, json!({"id":3,"op":"fence","root":"/p","kind":"release"})),
    ] {
        assert_eq!(serde_json::to_value(&request).unwrap(), wire);
        assert_eq!(serde_json::from_value::<BuilderRequest>(wire).unwrap(), request);
    }
}

// Fork protocol.ts:34-38.
#[test]
fn fence_drain_and_unfence_requests_use_wire_ops_and_ids() {
    for (request, wire, id) in [
        (BuilderRequest::Drain { id: 4, root: "/p".into() }, json!({"id":4,"op":"drain","root":"/p"}), 4),
        (BuilderRequest::Unfence { id: 5, root: "/p".into() }, json!({"id":5,"op":"unfence","root":"/p"}), 5),
    ] {
        assert_eq!(request.id(), id);
        assert_eq!(serde_json::to_value(&request).unwrap(), wire);
        assert_eq!(serde_json::from_value::<BuilderRequest>(wire).unwrap(), request);
    }
    assert_eq!(BuilderRequest::Fence { id: 6, root: "/p".into(), kind: None }.id(), 6);
}
