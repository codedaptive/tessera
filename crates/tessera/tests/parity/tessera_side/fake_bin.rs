//! The fake TESSERA_BIN: a shell script under `<root>/fake` that logs each call (argv, physical cwd, HOME,
//! CODEGRAPH_STATE_DIR, CODEGRAPH_PROJECT_IDLE_TIMEOUT_MS, CODEGRAPH_BUILDER_COLD_BUILD_DELAY_MS and
//! CODEGRAPH_BUILDER_EXIT_GRACE_MS) to `fake/log` and answers from files the test writes there: `reply.<n>`/`code.<n>` for the
//! n-th call, else `reply`/`code`. The n-th call waits before logging while `hold.<n>` exists; after
//! logging, when `clock` exists the call sets it to the contents of `clock.<n>` if present, else to n (a logical
//! clock the test hands the adapter as PARITY_READY_CLOCK_FILE). `delay.<n>` delays the call that many seconds
//! after the clock update, before it answers; `daemon ...` sources `stop.sh` when present, then exits 0.
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

const SCRIPT: &str = r#"#!/bin/sh
d='@DIR@'
n=$(( $(cat "$d/count" 2>/dev/null || echo 0) + 1 ))
echo "$n" > "$d/count"
while [ -f "$d/hold.$n" ]; do sleep 0.1; done
# Build the record before appending to reduce the window for a partial log; literal newlines delimit records.
rec="--- call
cwd=$(pwd -P)
home=${HOME-<unset>}
state=${CODEGRAPH_STATE_DIR-<unset>}
idle=${CODEGRAPH_PROJECT_IDLE_TIMEOUT_MS-<unset>}
delay=${CODEGRAPH_BUILDER_COLD_BUILD_DELAY_MS-<unset>}
grace=${CODEGRAPH_BUILDER_EXIT_GRACE_MS-<unset>}
"
for a in "$@"; do
  rec="${rec}arg=$a
"
done
printf '%s' "$rec" >> "$d/log"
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
