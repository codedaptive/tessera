//! Tests of `stage_search_sidecar`: unit cases.

use repo_state::git::temp_dir;

use super::stage_search_sidecar::stage_search_sidecar;

#[test]
fn stage_search_sidecar_stages_every_sidecar_file_or_none() {
    let sidecar = [
        ("tessera-search.db", "main"),
        ("tessera-search-delta.db", "delta"),
        ("tessera-search-base-3.db", "base"),
        ("tessera-search.db-shm", "shm"),
        ("tessera.db", "database"),
    ];
    let all_staged = vec![
        ("stage-search-base-3.db", "tessera-search-base-3.db", "base"),
        ("stage-search-delta.db", "tessera-search-delta.db", "delta"),
        ("stage-search.db", "tessera-search.db", "main"),
    ];
    let cases: [(&str, &[(&str, &str)], &[(&str, &str)], Vec<(&str, &str, &str)>); 4] = [
        ("absent WALs", &sidecar, &[], all_staged.clone()),
        ("empty WALs", &sidecar, &[("tessera-search.db-wal", ""), ("tessera-search-delta.db-wal", "")], all_staged),
        ("one WAL with frames", &sidecar, &[("tessera-search-delta.db-wal", "frames")], vec![]),
        ("no sidecar", &[("tessera.db", "database")], &[], vec![]),
    ];
    for (case, files, wals, expected) in cases {
        let root = temp_dir(&format!("stage-search-sidecar-{}", case.replace(' ', "-")));
        let source = root.join("source");
        let target = root.join("target");
        std::fs::create_dir_all(&source).unwrap();
        std::fs::create_dir_all(&target).unwrap();
        for (name, body) in files.iter().chain(wals.iter()) {
            std::fs::write(source.join(name), body).unwrap();
        }
        let staged = stage_search_sidecar(&source.join("tessera.db"), &target.join("stage"));
        let want: Vec<_> = expected.iter().map(|(copy, name, _)| (target.join(copy), name.to_string())).collect();
        assert_eq!(staged, want, "{case}");
        let mut left: Vec<_> =
            std::fs::read_dir(&target).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
        left.sort();
        let want_left: Vec<_> = expected.iter().map(|(copy, _, _)| copy.to_string()).collect();
        assert_eq!(left, want_left, "{case}: what is left in the target");
        for (copy, _, body) in &expected {
            assert_eq!(std::fs::read_to_string(target.join(copy)).unwrap(), *body, "{case}: {copy}");
        }
    }
}
