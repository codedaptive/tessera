#!/bin/sh
# The Done 9 check, one VCS library (MISSION Done 9; done/vcs/): every question Tessera asks version control goes
# through ccvcslib. (a) the source: no git spawn, git2 or gix use, or read of version control's files or state in
# production code under crates/; (b) the processes: every git child of ccting during a drive comes from ccvcslib.
#
#   crates/tessera/tests/parity/bin/done-9.sh [--work DIR]
#
# DIR defaults to PARITY_WORK/runs/done-9 (harness.conf) and is refused (exit 2) when it exists.
#
# Environment: TESSERA_BIN, a built release binary (require_release_bin, bin/lib.sh: anything else is refused, exit 3,
# before anything is made; this script never builds Tessera); PARITY_DONE_9_SOURCE (optional): the tree whose crates/
# the source check reads, default this repo's root.
#
# Steps:
#   1. The shim: DIR/shim/git, a sh script with the real git (`command -v git`, read before the shim is on PATH) and
#      the trace DIR/git-trace.log baked in. It walks its ancestors from its parent up (`ps -o ppid= -o comm=`, at most
#      16, stopping at pid 1 or a failed ps), appends `<chain>\t<args>` to the trace (chain: the ancestors' command base
#      names joined by ','; args: its arguments joined by \037, a newline or tab in one written as a space), then execs
#      the real git. ccvcslib resolves `git` from PATH (its git_program.rs) and crates/vcs runs a bare
#      `Command::new("git")`, so the shim sees both; ccting's server and builder are ccting processes, so their git
#      calls hold `ccting` in the chain, and the drive's own git calls do not.
#   2. The drive, with DIR/shim first on PATH: `sh bin/done-6.sh --drive-only --work DIR/drive` (an index, an overlay
#      registration and build, queries, edits, a landing and a sync), logged to DIR/drive.log; its exit is kept.
#   3. The Rust step, harness_done_9, once through `ccjin run --live tessera-parity-done-9` (a receipt under
#      validation/jin/), PATH without the shim, logged to DIR/step.log: it judges the source (9a) and the trace (9b1,
#      9b2) and writes DIR/VERDICT-done-9.txt, which is printed.
# DIR/git-trace.log, the logs and the verdict stay; done-6.sh removes its own repos and state.
#
# Exit codes: 0 every assertion PASS; 1 a step failed (the shim's set-up, the drive, or a Rust step that failed or
# printed no summary line; a failed drive still runs the Rust step); 2 a usage error or an existing DIR; 3 a TESSERA_BIN
# that is not a release build; 4 judged with a FAIL.
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
REPO_ROOT=$(cd "$PARITY_DIR/../../../.." && pwd)
usage='usage: bin/done-9.sh [--work DIR]'
dir=""
while [ $# -gt 0 ]; do
  case "$1" in
    --work) [ $# -ge 2 ] || { echo "$usage" >&2; exit 2; }; dir=$2; shift ;;
    *) echo "$usage" >&2; exit 2 ;;
  esac
  shift
done
. "$PARITY_DIR/bin/lib.sh"
require_release_bin done-9 || exit $?
[ -n "$dir" ] || dir="$PARITY_WORK/runs/done-9"
case "$dir" in /*) ;; *) dir="$PWD/$dir" ;; esac
[ ! -e "$dir" ] || { echo "done-9: $dir exists; move it away for a fresh run" >&2; exit 2; }
# The shim bakes paths in single quotes.
case "$dir" in *\'*) echo "done-9: $dir holds a single quote; choose another --work" >&2; exit 2 ;; esac
trace="$dir/git-trace.log"
verdict="$dir/VERDICT-done-9.txt"
log="$dir/step.log"

real_git=$(command -v git) || { echo "done-9: no git on PATH" >&2; exit 1; }
case "$real_git" in /*) ;; *) echo "done-9: git resolves to '$real_git', not a file" >&2; exit 1 ;; esac
mkdir -p "$dir/shim" && : >"$trace" || { echo "done-9: cannot make $dir" >&2; exit 1; }
cat >"$dir/shim/git" <<EOF || { echo "done-9: cannot write the shim" >&2; exit 1; }
#!/bin/sh
# done-9's git shim: records who started this git and with what arguments, then runs the real git.
chain=""
pid=\$PPID
n=0
while [ "\$n" -lt 16 ] && [ "\$pid" -gt 1 ]; do
  line=\$(/bin/ps -o ppid= -o comm= -p "\$pid" 2>/dev/null) || break
  read -r ppid comm <<LINE
\$line
LINE
  [ -n "\$comm" ] || break
  chain="\$chain\${chain:+,}\${comm##*/}"
  pid=\$ppid
  n=\$((n + 1))
done
args=\$(for a in "\$@"; do printf '%s\037' "\$a"; done | tr '\n\t' '  ')
printf '%s\t%s\n' "\$chain" "\${args%?}" >>'$trace'
exec '$real_git' "\$@"
EOF
chmod 755 "$dir/shim/git" || exit 1

echo "done-9: drive with the git shim, run folder $dir"
(PATH="$dir/shim:$PATH"; export PATH; sh "$PARITY_DIR/bin/done-6.sh" --drive-only --work "$dir/drive") >"$dir/drive.log" 2>&1
drive_rc=$?
[ "$drive_rc" -eq 0 ] || { echo "done-9: the drive failed (exit $drive_rc); see $dir/drive.log" >&2; tail -20 "$dir/drive.log" >&2; }
echo "done-9: $(wc -l <"$trace" | tr -d ' ') git calls traced in $trace"

# The Rust step. A command check whose filter matched no test still exits 0, so the summary line is the proof it ran.
(cd "$REPO_ROOT" && env -u CARGO_TARGET_DIR PARITY_DONE_9_TRACE="$trace" \
  PARITY_DONE_9_SOURCE="${PARITY_DONE_9_SOURCE:-$REPO_ROOT}" PARITY_DONE_9_VERDICT="$verdict" \
  ccjin run --live tessera-parity-done-9) >"$log" 2>&1 || {
  echo "done-9: the Rust step failed; see $log" >&2; tail -20 "$log" >&2; exit 1; }
grep -q '^done-9: judged' "$log" || { echo "done-9: the Rust step did not run; see $log" >&2; tail -20 "$log" >&2; exit 1; }
cat "$verdict"
[ "$drive_rc" -eq 0 ] || exit 1
grep -q '^done-9: judged [0-9]* assertions, 0 failed$' "$verdict" && exit 0
exit 4
