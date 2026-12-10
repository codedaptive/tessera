#![cfg(target_os = "macos")]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

use crate::cleanup::{base_env, build_sandbox, run_sh_in, set_var};
use crate::test_dir::TestDir;

/// The fake's botlink: `list` names `$listed`; a call of `$refused` answers as Ting refuses an unknown tool (exit 1);
/// a call of `$answered` keeps its arguments.
const FAKE: &str = r##"#!/bin/sh
if [ "$1" = botlink ] && [ "$2" = list ]; then
  echo '{"tools":[{"name":"$listed"}]}'
elif [ "$1" = botlink ] && [ "$2" = call ] && [ "$3" = "$refused" ]; then
  echo '{"ok":false,"error":"tool error: {\"code\":-32602,\"message\":\"Unknown tool: $refused\"}"}'
  exit 1
elif [ "$1" = botlink ] && [ "$2" = call ] && [ "$3" = "$answered" ]; then
  printf '%s' "$4" >"$FAKE_DIR/orphaned-args.json"
  echo '{}'
else
  echo '{}'
fi
"##;

#[test]
fn done_11_sh_sends_symbols_to_orphaned_by() {
    for (case, listed, refused, answered) in [
        ("bare name", "orphaned_by", "none", "orphaned_by"),
        ("unknown bare name, asked again with the prefix (pre-0.2.0 bridge)", "codegraph_orphaned_by", "orphaned_by", "codegraph_orphaned_by"),
    ] {
        let root = TestDir::new("done-11-sh");
        let corpus = build_sandbox(&root.path, &[]);
        let fixture = root.path.join("crates/tessera/tests/parity/done/xiu/fixture");
        fs::create_dir_all(fixture.parent().unwrap()).unwrap();
        assert!(Command::new("cp").arg("-R")
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/done/xiu/fixture"))
            .arg(&fixture).status().unwrap().success());
        let bin = root.path.join("fake-tessera");
        let fake = FAKE.replace("$listed", listed).replace("$refused", refused).replace("$answered", answered);
        fs::write(&bin, fake).unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        let nm = root.path.join("jin-bin/nm");
        fs::write(&nm, "#!/bin/sh\nexit 0\n").unwrap();
        fs::set_permissions(&nm, fs::Permissions::from_mode(0o755)).unwrap();
        let mut env = base_env(&root.path, &corpus);
        set_var(&mut env, "TMPDIR", root.path.to_str().unwrap());
        set_var(&mut env, "TESSERA_BIN", bin.to_str().unwrap());
        let out = run_sh_in(&root.path.join("crates/tessera/tests/parity/bin/done-11.sh"), &[], &env, &root.path);
        let args = fs::read_to_string(root.path.join("orphaned-args.json"))
            .unwrap_or_else(|_| panic!("{case}: b3 was not called: {} {}", out.stdout, out.stderr));
        let args: serde_json::Value = serde_json::from_str(&args).unwrap();
        assert_eq!(args.get("symbols"), Some(&serde_json::json!(["src/other.rs::wrap"])), "{case}: b3: {args}");
        assert!(args.get("ids").is_none(), "{case}: b3: {args}");
    }
}
