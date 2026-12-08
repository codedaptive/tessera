#!/bin/sh
# The MISSION Done 14 check (SPEC-codegraph-server rules 49 to 51; crates/tessera/tests/parity/README.md): Tessera's
# raw answers of done/uncertainty/forms.tsv, judged once by harness_done_14 for the uncertainty marks, their
# agreement with suspects and what the confidence number is said to mean. Tessera side only: the fork prints none of it.
#
#   crates/tessera/tests/parity/bin/done-14.sh [--out FILE]
#
# Environment: TESSERA_BIN, a built release binary (require_release_bin, bin/lib.sh: anything else is refused, exit 3,
# before anything is made; this script never builds Tessera); harness.conf's PARITY_WORK, CORPUS_COMMIT (its corpus
# cache, PARITY_WORK/corpus, is made by bin/prepare-corpus.sh when missing).
#
# Steps, in the run root PARITY_WORK/runs/done-14 (refused when it exists, as every run root is; its clone, repo/,
# state and home are removed when the run ends, and every process the run started is stopped then):
#   clone the pinned corpus to repo/ and build its index (the answer is the run root's index.txt);
#   ask each forms.tsv row, in file order, with lib.sh's capture: route query through `tool query <repo> <args...>`,
#   route cli through `tool cli <repo> <args...>`, route call through `tool call <repo> <tool> <json>` with each
#   `<repo>` in the JSON replaced by the clone's path.
# Then harness_done_14, once, through `ccjin run --live tessera-parity-done-14` (a receipt under validation/jin/),
# with PARITY_DONE_ANSWERS (the answers folder), PARITY_DONE_DOCS (this repo's docs/lanes/resolve.md, the confidence
# table rule 51 asks for) and PARITY_DONE_REPORT (the --out file). It prints one line per rule verdict and ends
# `done-14: judged <a> answers, <p> PASS, <f> FAIL`.
#
# Writes, under PARITY_WORK/done-14 (refused, exit 2, when it exists, so a run never mixes with an earlier run's
# answers: move the earlier folder away first): answers/<answer id>.txt (lib.sh's capture form) and judge.log; the
# verdicts at --out FILE (its folder is made; default REPORT.txt there), whose path ends the last line printed.
#
# Exit codes: 0 every rule PASSes; 1 a rule FAILs, or a step failed (the clone, the index, a judge step that failed or
# printed no summary line); 2 a usage error (any argument but --out FILE) or an existing folder; 3 a TESSERA_BIN that
# is not a release build.
set -u
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
REPO_ROOT=$(cd "$PARITY_DIR/../../../.." && pwd)
usage='usage: bin/done-14.sh [--out FILE]'
out=""
while [ $# -gt 0 ]; do
  case "$1" in
    --out) [ $# -ge 2 ] || { echo "$usage" >&2; exit 2; }; out=$2; shift ;;
    *) echo "$usage" >&2; exit 2 ;;
  esac
  shift
done
. "$PARITY_DIR/bin/lib.sh"
require_release_bin done-14 || exit $?
dir="$PARITY_WORK/done-14"
[ ! -e "$dir" ] || { echo "done-14: $dir exists; move it away for a fresh run" >&2; exit 2; }
[ -n "$out" ] || out="$dir/REPORT.txt"
# Absolute, since the judge step runs from the repo root and a relative --out names the caller's folder.
case "$out" in /*) ;; *) out="$PWD/$out" ;; esac
answers="$dir/answers"
run="$PARITY_WORK/runs/done-14"

mkdir -p "$PARITY_WORK"
sh "$PARITY_DIR/bin/prepare-corpus.sh" || exit 1
mkdir -p "$answers" "$(dirname "$out")" || exit 1

# ask_forms <repo>: one answer per forms.tsv row.
ask_forms() {
  repo=$1
  grep -v '^#' "$PARITY_DIR/done/uncertainty/forms.tsv" | while IFS= read -r line; do
    [ -n "$line" ] || continue
    # Split on tabs into the positional parameters: <route> <answer id> <args...>.
    old_ifs=$IFS; IFS='	'; set -f; set -- $line; set +f; IFS=$old_ifs
    route=$1; id=$2; shift 2
    case "$route" in
      query|cli) capture "$answers/$id.txt" tool "$route" "$repo" "$@" ;;
      call) capture "$answers/$id.txt" tool call "$repo" "$1" "$(printf '%s' "$2" | sed "s|<repo>|$repo|g")" ;;
      *) echo "done-14: unknown route '$route' for $id; not asked" >&2; continue ;;
    esac
    echo "  $id (exit $?)"
  done
}

# The Tessera side. A subshell, since own_run's exit trap belongs to the shell that owns the run.
(
  SIDE=tessera
  side_env "$run"
  own_run "$run" repo
  make_side_dirs || exit 1
  echo "done-14: run folder $run"
  clone_corpus "$run/repo" || { echo "done-14: cannot clone the corpus to $run/repo" >&2; exit 1; }
  capture "$run/index.txt" tool index "$run/repo" || { echo "done-14: index failed: $run/index.txt" >&2; exit 1; }
  ask_forms "$run/repo"
) || exit $?

# The judge step. A command check whose filter matched no test still exits 0, so the summary line is the proof it ran.
log="$dir/judge.log"
(cd "$REPO_ROOT" && env -u CARGO_TARGET_DIR PARITY_DONE_ANSWERS="$answers" PARITY_DONE_DOCS="$REPO_ROOT/docs/lanes/resolve.md" \
  PARITY_DONE_REPORT="$out" ccjin run --live tessera-parity-done-14) >"$log" 2>&1 || {
  echo "done-14: the judge step failed; see $log" >&2; tail -20 "$log" >&2; exit 1; }
summary=$(grep '^done-14: judged' "$log") || {
  echo "done-14: the judge step did not run; see $log" >&2; tail -20 "$log" >&2; exit 1; }
echo "$summary"
echo "done-14: verdicts in $out"
case "$summary" in *" 0 FAIL") exit 0 ;; *) exit 1 ;; esac
