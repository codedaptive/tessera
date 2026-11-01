use super::{BuilderFreshness, BuilderPush, BuilderReply, BuilderToServer, EnsureOutcome};

#[test]
fn replies_have_the_forks_two_shapes() {
    let ok = BuilderToServer::Reply(BuilderReply {
        id: 7,
        ok: true,
        result: Some(serde_json::to_value(EnsureOutcome::Ready { root: "/p".into() }).unwrap()),
        error: None,
        error_name: None,
    });
    assert_eq!(ok.to_line(), "{\"id\":7,\"ok\":true,\"result\":{\"kind\":\"ready\",\"root\":\"/p\"}}\n");
    let failed = BuilderToServer::Reply(BuilderReply {
        id: 8,
        ok: false,
        result: None,
        error: Some("held\nby another".into()),
        error_name: Some("LockUnavailableError".into()),
    });
    let line = failed.to_line();
    assert_eq!(line, "{\"id\":8,\"ok\":false,\"error\":\"held\\nby another\",\"errorName\":\"LockUnavailableError\"}\n");
    assert_eq!(line.matches('\n').count(), 1, "one line");
}

#[test]
fn pushes_have_the_forks_ops_and_fields() {
    let state = BuilderFreshness {
        root: "/p".into(),
        watching: true,
        degraded_reason: None,
        recovering: false,
        pending_files: vec!["src/a.rs".into()],
    };
    let lines: Vec<String> = [
        BuilderPush::Ready { pid: 42 },
        BuilderPush::Freshness { state },
        BuilderPush::Released { root: "/p".into() },
    ]
    .into_iter()
    .map(|push| BuilderToServer::Push(push).to_line())
    .collect();
    assert_eq!(
        lines,
        [
            "{\"op\":\"ready\",\"pid\":42}\n",
            "{\"op\":\"freshness\",\"state\":{\"root\":\"/p\",\"watching\":true,\"degradedReason\":null,\
             \"recovering\":false,\"pendingFiles\":[\"src/a.rs\"]}}\n",
            "{\"op\":\"released\",\"root\":\"/p\"}\n",
        ]
    );
}

#[test]
fn a_line_reads_back_as_a_reply_when_it_has_an_id_and_as_a_push_otherwise() {
    let reply: BuilderToServer = serde_json::from_str(r#"{"id":1,"ok":true}"#).unwrap();
    assert!(matches!(reply, BuilderToServer::Reply(BuilderReply { id: 1, ok: true, result: None, .. })));
    let push: BuilderToServer = serde_json::from_str(r#"{"op":"released","root":"/p"}"#).unwrap();
    assert_eq!(push, BuilderToServer::Push(BuilderPush::Released { root: "/p".into() }));
}
