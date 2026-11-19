use super::server_sync_route::server_sync_route_with;
use ::server_host::control::SyncRouteOutcome;
use ::shared::test_support::TempDir;
use std::{cell::Cell, path::Path, time::Duration};

#[test]
fn zut_relative_state_dir_has_no_server_and_makes_no_request() {
    let calls = Cell::new(0);
    let outcome = server_sync_route_with(Path::new("/project/root"), Some("relative/state"), None, None, &|_, _, _| {
        calls.set(calls.get() + 1);
        SyncRouteOutcome::Synced
    });
    assert_eq!(outcome, SyncRouteOutcome::NoServer);
    assert_eq!(calls.get(), 0);
}

#[test]
fn zut_missing_state_dir_and_home_has_no_server_and_makes_no_request() {
    let calls = Cell::new(0);
    let outcome = server_sync_route_with(Path::new("/project/root"), None, None, None, &|_, _, _| {
        calls.set(calls.get() + 1);
        SyncRouteOutcome::Synced
    });
    assert_eq!(outcome, SyncRouteOutcome::NoServer);
    assert_eq!(calls.get(), 0);
}

mod integration {
    use super::*;

    #[test]
    fn zit_nonexistent_state_dir_has_no_server_and_makes_no_request() {
        let dir = TempDir::new("fresh-route-missing");
        let missing = dir.join("missing");
        let calls = Cell::new(0);
        let outcome = server_sync_route_with(Path::new("/project/root"), Some(missing.to_str().unwrap()), None, None, &|_, _, _| {
            calls.set(calls.get() + 1);
            SyncRouteOutcome::Synced
        });
        assert_eq!(outcome, SyncRouteOutcome::NoServer);
        assert_eq!(calls.get(), 0);
    }

    #[test]
    fn zit_existing_state_dir_requests_with_canonical_paths_root_and_hello_timeout() {
        let dir = TempDir::new("fresh-route-existing");
        let raw = dir.path.join(".");
        let root = Path::new("/project/root");
        for expected in [
            SyncRouteOutcome::Synced,
            SyncRouteOutcome::NoServer,
            SyncRouteOutcome::NotRouted("r".into()),
            SyncRouteOutcome::LockContended("held".into()),
            SyncRouteOutcome::Failed("boom".into()),
        ] {
            let calls = Cell::new(0);
            let outcome = server_sync_route_with(root, Some(raw.to_str().unwrap()), None, None, &|paths, received, timeout| {
                calls.set(calls.get() + 1);
                assert_eq!(paths.state_dir, dir.path);
                assert_eq!(received, root);
                assert_eq!(timeout, Duration::from_secs(5));
                expected.clone()
            });
            assert_eq!(outcome, expected);
            assert_eq!(calls.get(), 1);
        }
    }
}
