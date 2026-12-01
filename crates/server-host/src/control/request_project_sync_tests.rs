use super::{request_project_sync, SyncRouteOutcome};
use crate::daemon::ServerPaths;
use ::shared::test_repo::TempDir;
use std::path::Path;
use std::time::Duration;

mod integration {
    use super::*;

    #[test]
    fn zit_nonexistent_candidates_mean_no_server() {
        let temp = TempDir::new("sync-no-server");
        let paths = ServerPaths {
            state_dir: temp.path.clone(),
            state_id: "test".into(),
            pid_file: temp.path.join("server.pid"),
            log_file: temp.path.join("server.log"),
            http_port_file: temp.path.join("http-port"),
            sockets: vec![temp.path.join("missing-a.sock"), temp.path.join("missing-b.sock")],
        };
        assert_eq!(request_project_sync(&paths, Path::new("/r"), Duration::from_secs(1)), SyncRouteOutcome::NoServer);
    }
}
