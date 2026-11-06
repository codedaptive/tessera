# Shared by bin/*.sh and scenarios/*.sh (sourced, never run). Needs PARITY_DIR, the tests/parity folder.
# shellcheck shell=sh
. "$PARITY_DIR/harness.conf"

# The adapter, for the side this run uses ($SIDE: fork or tessera).
tool() { sh "$PARITY_DIR/tool/tool.sh" "$SIDE" "$@"; }

# require_tool: exits with the adapter's code (3: not built) when this side's tool cannot run. Call it after
# side_env and before making anything.
require_tool() { tool version >/dev/null || exit $?; }

# capture <answer-file> <command...>: runs the command and writes one answer file: its stdout, then its stderr
# under a "--- stderr ---" line when there is any, then "--- exit <code> ---". Returns the command's exit code.
# The command reads /dev/null: a caller looping over a pipe keeps its own input.
capture() {
  _f=$1; shift
  mkdir -p "$(dirname "$_f")"
  "$@" </dev/null >"$_f.out" 2>"$_f.err"
  _rc=$?
  { cat "$_f.out"
    if [ -s "$_f.err" ]; then echo "--- stderr ---"; cat "$_f.err"; fi
    echo "--- exit $_rc ---"; } >"$_f"
  rm -f "$_f.out" "$_f.err"
  return $_rc
}

# fresh_dir <dir>: an empty folder at <dir> that the harness owns. A folder already there is removed only when it
# carries the harness's .parity-run marker (a folder the harness made); any other folder stops the run.
fresh_dir() {
  if [ -e "$1" ]; then
    [ -f "$1/.parity-run" ] || { echo "parity: $1 exists and is not a harness folder; not touching it" >&2; exit 2; }
    rm -rf "$1"
  fi
  mkdir -p "$1" && touch "$1/.parity-run"
}

# clone_corpus <dest>: a throwaway clone of the corpus at CORPUS_COMMIT, from the local corpus cache.
clone_corpus() {
  git clone --quiet --no-checkout "$PARITY_WORK/corpus" "$1" && git -C "$1" checkout --quiet --detach "$CORPUS_COMMIT"
}

# wait_until <seconds> <command...>: runs the command every 0.2 s until it succeeds (returns 0) or <seconds> pass
# (returns 1). A scenario waits on the event it needs, never a fixed sleep.
wait_until() {
  _end=$(( $(date +%s) + $1 )); shift
  until "$@" >/dev/null 2>&1; do
    [ "$(date +%s)" -lt "$_end" ] || return 1
    sleep 0.2
  done
}

# job_line <edge> <kind> <root> [after-line]: the 1-based line number in `tool jobs` of the first such job after
# line [after-line] (default 0); fails when there is none yet.
job_line() {
  tool jobs | awk -v e="$1" -v k="$2" -v r="$3" -v a="${4:-0}" \
    'NR > a && $1 == e && $2 == k && $3 == r { print NR; found = 1; exit } END { exit !found }'
}

# yes_no <command...>: "yes" when the command succeeds, else "no".
yes_no() { if "$@" >/dev/null 2>&1; then echo yes; else echo no; fi; }

# side_env <run-dir>: the adapter's environment for a run folder (its own state dir and HOME). Makes nothing;
# make_side_dirs creates the two folders once the run folder is fresh.
side_env() {
  export PARITY_FORK="$PARITY_WORK/fork" PARITY_STATE="$1/state" PARITY_HOME="$1/home"
}
make_side_dirs() { mkdir -p "$PARITY_STATE" "$PARITY_HOME"; }
