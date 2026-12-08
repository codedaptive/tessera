#!/bin/sh
# The Done 15 check (SPEC-codegraph-server rules 52 to 56; crates/tessera/tests/parity/README.md): every answer
# names the index state it came from, and four scripted cases show source and relationships from one state, Tessera
# side only (the fork prints none of this). Judged once by harness_done_15 on the raw answers.
#
#   crates/tessera/tests/parity/bin/done-15.sh [--out FILE]
#
# Environment: TESSERA_BIN, a built release binary (require_release_bin, bin/lib.sh: anything else is refused, exit 3,
# before anything is made; this script never builds Tessera); harness.conf's PARITY_WORK (its corpus/ cache is made by
# bin/prepare-corpus.sh from CORPUS_SOURCE when missing).
#
# Steps, each on its own throwaway corpus clone with its own state dir, under the run root PARITY_WORK/runs/done-15
# (refused when it exists, as every run root is, and owned by this script, own_run; each step owns its folder inside
# it, queries/ or case-<case>/, as a scenario does, and removes its clone, state and home when it ends):
#   done/freshness/queries.sh: the clone indexed once and left alone, then every row of queries.tsv asked as
#     bin/run-harness.sh asks it, the JSON form of each CLI command queries.tsv asks only in text, the CLI's grep with
#     hits and with none, and callers of a missing symbol (guidance), text and JSON;
#   done/freshness/cases/edit-while-query.sh, branch-switch.sh, copied-in.sh, cut-short.sh: the four cases (each
#     script's header says what it does).
# Then harness_done_15, once, through `ccjin run --live tessera-parity-done-15` (a receipt under validation/jin/): one
# line per rule verdict,
# `rule <n> <answer>: PASS|FAIL: <why>|NOT RUN: <why> ([line <l>; ]<zone> <file>:<line>)`, then
# `done-15: judged <a> answers, <p> PASS, <f> FAIL, <n> NOT RUN`.
#
# Writes, under PARITY_WORK/done-15 (refused, exit 2, when it exists, so a run never mixes with an earlier run's
# answers: move the earlier folder away first): answers/<tool>/<id>.txt, answers/facts.tsv and answers/skipped.tsv
# (queries.sh), answers/case/<case>/<step>.txt and facts.tsv (the cases), each answer raw in lib.sh's capture form;
# done-15.log (the Rust step's output); and the verdicts at --out FILE (its folder is made; default REPORT.md there),
# whose path ends the last line printed.
#
# Exit codes: 0 every verdict PASS; 1 a rule FAILs or is NOT RUN, a step failed (a clone or index, a case script, the
# Rust step), or the Rust step printed no summary line; 2 a usage error (any argument but --out FILE, or CORPUS_SOURCE
# not set when the corpus cache must be made) or an existing folder; 3 a TESSERA_BIN that is not a release build.
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
REPO_ROOT=$(cd "$PARITY_DIR/../../../.." && pwd)
usage='usage: bin/done-15.sh [--out FILE]'
out=""
while [ $# -gt 0 ]; do
  case "$1" in
    --out) [ $# -ge 2 ] || { echo "$usage" >&2; exit 2; }; out=$2; shift ;;
    *) echo "$usage" >&2; exit 2 ;;
  esac
  shift
done
. "$PARITY_DIR/bin/lib.sh"
require_release_bin done-15 || exit $?
dir="$PARITY_WORK/done-15"
run="$PARITY_WORK/runs/done-15"
[ ! -e "$dir" ] || { echo "done-15: $dir exists; move it away for a fresh run" >&2; exit 2; }
[ ! -e "$run" ] || { echo "done-15: $run exists; choose a new run location" >&2; exit 2; }
[ -n "$out" ] || out="$dir/REPORT.md"
# Absolute, since the Rust step runs from the repo root and a relative --out names the caller's folder.
case "$out" in /*) ;; *) out="$PWD/$out" ;; esac
answers="$dir/answers"
mkdir -p "$PARITY_WORK" && sh "$PARITY_DIR/bin/prepare-corpus.sh" || exit $?
# The run root is this shell's (own_run): its exit trap stops anything of the root's state dir and removes state and
# home; each step below owns its own folder inside it.
SIDE=tessera
side_env "$run"; require_tool; own_run "$run"; make_side_dirs || exit 1
mkdir -p "$answers" "$(dirname "$out")" || exit 1

step_rc=0
echo "done-15: queries, run folder $run/queries"
sh "$PARITY_DIR/done/freshness/queries.sh" "$run/queries" "$answers" || step_rc=1
for c in edit-while-query branch-switch copied-in cut-short; do
  echo "done-15: case $c, run folder $run/case-$c"
  sh "$PARITY_DIR/done/freshness/cases/$c.sh" "$run/case-$c" "$answers" || step_rc=1
done

# The Rust step. A command check whose filter matched no test still exits 0, so the summary line is the proof it ran.
log="$dir/done-15.log"
(cd "$REPO_ROOT" && env -u CARGO_TARGET_DIR PARITY_DONE_ANSWERS="$answers" PARITY_DONE_REPORT="$out" \
  ccjin run --live tessera-parity-done-15) >"$log" 2>&1 || {
  echo "done-15: the judge step failed; see $log" >&2; tail -20 "$log" >&2; exit 1; }
summary=$(grep '^done-15: judged' "$log") || {
  echo "done-15: the judge step did not run; see $log" >&2; tail -20 "$log" >&2; exit 1; }
echo "$summary"
echo "done-15: verdicts in $out"
case "$summary" in *", 0 FAIL, 0 NOT RUN") exit "$step_rc" ;; *) exit 1 ;; esac
