#![cfg(target_os = "macos")]

use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};

use crate::cleanup::{base_env, build_sandbox, run_sh_in, set_var};
use crate::test_dir::TestDir;

struct ShortRoot(PathBuf);

impl Drop for ShortRoot {
    fn drop(&mut self) {
        fs::remove_file(&self.0).unwrap();
    }
}

#[test]
fn done_7_sh_refuses_only_overlong_state_socket_paths() {
    let root = TestDir::new("7");
    let short_root = if root.path.as_os_str().len() > 80 {
        let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
        let mut n = 0;
        loop {
            let path = checkout.join(format!("s{}-{n}", std::process::id()));
            assert!(path.as_os_str().len() <= 80, "checkout path is too long for a short fixture alias");
            match symlink(&root.path, &path) {
                Ok(()) => break Some(ShortRoot(path)),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
                Err(error) => panic!("could not create {}: {error}", path.display()),
            }
        }
    } else {
        None
    };
    let work_root = short_root.as_ref().map_or(&root.path, |root| &root.0);
    let corpus = build_sandbox(&root.path, &[]);
    fs::copy("/usr/bin/true", root.path.join("tessera-true")).unwrap();
    let shim = root.path.join("jin-bin/git");
    fs::write(&shim, "#!/bin/sh\nexit 1\n").unwrap();
    fs::set_permissions(&shim, fs::Permissions::from_mode(0o755)).unwrap();
    let mut env = base_env(&root.path, &corpus);
    set_var(&mut env, "TMPDIR", root.path.to_str().unwrap());
    set_var(&mut env, "TESSERA_BIN", root.path.join("tessera-true").to_str().unwrap());
    let script = root.path.join("crates/tessera/tests/parity/bin/done-7.sh");
    let mut failed = Vec::new();
    for (name, bytes, refused) in [("boundary", 82, false), ("over limit", 83, true)] {
        if std::panic::catch_unwind(|| {
            let dir = work_root.join("a".repeat(bytes - work_root.as_os_str().len() - 1));
            assert_eq!(dir.as_os_str().len(), bytes, "{name}");
            let out = run_sh_in(&script, &["--drive-only", "--work", dir.to_str().unwrap()], &env, &root.path);
            if refused {
                assert_eq!(out.code, 2, "{name}: {} {}", out.stdout, out.stderr);
                assert!(out.stderr.contains("100-byte limit"), "{name}: {}", out.stderr);
                assert!(!dir.exists(), "{name}: work directory was created");
            } else {
                assert!(!out.stderr.contains("100-byte limit"), "{name}: {}", out.stderr);
            }
        }).is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
