use super::{fresh_sync_failure::FreshSyncFailure, route_sync::route_sync};
use ::server_host::control::SyncRouteOutcome;
use std::{cell::Cell, path::Path};

#[test]
fn zut_synced_returns_ok_without_running_in_process() {
    let root = Path::new("/project/root");
    let routes = Cell::new(0);
    let calls = Cell::new(0);
    let result = route_sync(root, &|received| {
        assert_eq!(received, root);
        routes.set(routes.get() + 1);
        SyncRouteOutcome::Synced
    }, &|_| {
        calls.set(calls.get() + 1);
        Err(FreshSyncFailure::Failed("unexpected".into()))
    });
    assert_eq!(result, Ok(()));
    assert_eq!((routes.get(), calls.get()), (1, 0));
}

#[test]
fn zut_no_server_runs_in_process_and_returns_ok() {
    let root = Path::new("/project/root");
    let routes = Cell::new(0);
    let calls = Cell::new(0);
    let result = route_sync(root, &|received| {
        assert_eq!(received, root);
        routes.set(routes.get() + 1);
        SyncRouteOutcome::NoServer
    }, &|received| {
        assert_eq!(received, root);
        calls.set(calls.get() + 1);
        Ok(())
    });
    assert_eq!(result, Ok(()));
    assert_eq!((routes.get(), calls.get()), (1, 1));
}

#[test]
fn zut_no_server_returns_in_process_failure() {
    let root = Path::new("/project/root");
    let routes = Cell::new(0);
    let calls = Cell::new(0);
    let result = route_sync(root, &|received| {
        assert_eq!(received, root);
        routes.set(routes.get() + 1);
        SyncRouteOutcome::NoServer
    }, &|received| {
        assert_eq!(received, root);
        calls.set(calls.get() + 1);
        Err(FreshSyncFailure::Failed("x".into()))
    });
    assert_eq!(result, Err(FreshSyncFailure::Failed("x".into())));
    assert_eq!((routes.get(), calls.get()), (1, 1));
}

#[test]
fn zut_not_routed_runs_in_process() {
    let root = Path::new("/project/root");
    let routes = Cell::new(0);
    let calls = Cell::new(0);
    let result = route_sync(root, &|received| {
        assert_eq!(received, root);
        routes.set(routes.get() + 1);
        SyncRouteOutcome::NotRouted("r".into())
    }, &|received| {
        assert_eq!(received, root);
        calls.set(calls.get() + 1);
        Err(FreshSyncFailure::Failed("x".into()))
    });
    assert_eq!(result, Err(FreshSyncFailure::Failed("x".into())));
    assert_eq!((routes.get(), calls.get()), (1, 1));
}

#[test]
fn zut_lock_contention_does_not_run_in_process() {
    let root = Path::new("/project/root");
    let routes = Cell::new(0);
    let calls = Cell::new(0);
    let result = route_sync(root, &|received| {
        assert_eq!(received, root);
        routes.set(routes.get() + 1);
        SyncRouteOutcome::LockContended("held".into())
    }, &|_| {
        calls.set(calls.get() + 1);
        Ok(())
    });
    assert_eq!(result, Err(FreshSyncFailure::LockContended));
    assert_eq!((routes.get(), calls.get()), (1, 0));
}

#[test]
fn zut_routed_failure_does_not_run_in_process() {
    let root = Path::new("/project/root");
    let routes = Cell::new(0);
    let calls = Cell::new(0);
    let result = route_sync(root, &|received| {
        assert_eq!(received, root);
        routes.set(routes.get() + 1);
        SyncRouteOutcome::Failed("boom".into())
    }, &|_| {
        calls.set(calls.get() + 1);
        Ok(())
    });
    assert_eq!(result, Err(FreshSyncFailure::Failed("boom".into())));
    assert_eq!((routes.get(), calls.get()), (1, 0));
}
