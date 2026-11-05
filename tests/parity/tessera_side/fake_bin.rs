//! The fake TESSERA_BIN: a shell script under `<root>/fake` that logs each call (argv, physical cwd, HOME and
//! CODEGRAPH_STATE_DIR) to `fake/log` and answers from files the test writes there: `reply.<n>`/`code.<n>` for the
//! n-th call, else `reply`/`code`; when `clock` exists the n-th call sets it to the contents of `clock.<n>`
//! when that file exists, else to n (a logical clock the test hands the adapter as PARITY_READY_CLOCK_FILE); `delay.<n>` holds the n-th call that many seconds after it is logged, before it
//! answers; `daemon ...` sources `stop.sh` when present, then exits 0.
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

const SCRIPT: &str = r#"#!/bin/sh
d='@DIR@'
n=$(( $(cat "$d/count" 2>/dev/null || echo 0) + 1 ))
echo "$n" > "$d/count"
{
  echo '--- call'
  echo "cwd=$(pwd -P)"
  echo "home=${HOME-<unset>}"
  echo "state=${CODEGRAPH_STATE_DIR-<unset>}"
  for a in "$@"; do echo "arg=$a"; done
} >> "$d/log"
if [ -f "$d/clock" ]; then
  if [ -f "$d/clock.$n" ]; then cat "$d/clock.$n" > "$d/clock"; else echo "$n" > "$d/clock"; fi
fi
[ -f "$d/delay.$n" ] && sleep "$(cat "$d/delay.$n")"
if [ "${1:-}" = daemon ]; then
  [ -f "$d/stop.sh" ] && . "$d/stop.sh"
  exit 0
fi
r="$d/reply.$n"; [ -f "$r" ] || r="$d/reply"
c="$d/code.$n"; [ -f "$c" ] || c="$d/code"
[ -f "$r" ] && cat "$r"
exit "$(cat "$c" 2>/dev/null || echo 0)"
"#;

pub fn fake_bin(root: &Path) -> PathBuf {
    let dir = root.join("fake");
    fs::create_dir_all(&dir).unwrap();
    let bin = dir.join("tessera");
    fs::write(&bin, SCRIPT.replace("@DIR@", &dir.display().to_string())).unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
    bin
}
