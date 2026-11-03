# Shared by bin/lang-fetch.sh and bin/lang-harness.sh (sourced, never run). Needs PARITY_DIR and harness.conf;
# run_language and place_golden also need bin/lib.sh (tool, capture, side_env, own_run, make_side_dirs) and SIDE.
# shellcheck shell=sh

# sample_languages: every language in samples.tsv, in file order.
sample_languages() { grep -v '^#' "$PARITY_DIR/samples.tsv" | cut -f1; }

# sample_field <language> <n> / symbol_field <language> <n>: field n of the language's row in samples.tsv
# (2 url, 3 commit) or lang-symbols.tsv (2 indexed_as, 3 type, 4 func, 5 file, 6 dir); nothing when it has no row.
sample_field() { grep -v '^#' "$PARITY_DIR/samples.tsv" | awk -F '\t' -v l="$1" -v n="$2" '$1 == l { print $n; exit }'; }
symbol_field() { grep -v '^#' "$PARITY_DIR/lang-symbols.tsv" | awk -F '\t' -v l="$1" -v n="$2" '$1 == l { print $n; exit }'; }

# sample_dir <url>: the sample's checkout, LANG_TEST_DIR/<owner>__<repo>. Rows naming one URL share it.
sample_dir() {
  _r=${1%.git}; _repo=${_r##*/}; _r=${_r%/*}; _owner=${_r##*/}
  echo "$LANG_TEST_DIR/${_owner}__${_repo}"
}

# sample_at <dir> <commit>: the checkout at <dir> is at <commit> (a full sha).
sample_at() { [ "$(git -C "$1" rev-parse --verify --quiet HEAD 2>/dev/null)" = "$2" ]; }

# lang_queries <language>: the language's queries, tab-separated <tool> <id> <args...>: every `*` row of
# lang-queries.tsv and the language's own rows, with {TYPE}, {FUNC}, {FILE} and {DIR} filled from lang-symbols.tsv
# (literal replacement: a value may hold any character but a tab).
lang_queries() {
  grep -v '^#' "$PARITY_DIR/lang-queries.tsv" | awk -F '\t' -v OFS='\t' -v l="$1" \
    -v t="$(symbol_field "$1" 3)" -v f="$(symbol_field "$1" 4)" -v p="$(symbol_field "$1" 5)" -v d="$(symbol_field "$1" 6)" '
    function fill(s, key, val,   i, out) {
      out = ""
      while ((i = index(s, key)) > 0) { out = out substr(s, 1, i - 1) val; s = substr(s, i + length(key)) }
      return out s
    }
    $1 == "*" || $1 == l {
      line = ""
      for (n = 2; n <= NF; n++) {
        v = fill(fill(fill(fill($n, "{TYPE}", t), "{FUNC}", f), "{FILE}", p), "{DIR}", d)
        line = (n == 2) ? v : line OFS v
      }
      print line
    }'
}

# run_language <language> <run-dir> <sample> <commit>: clones the sample into <run-dir>/repo, builds its index and
# answers every query into <run-dir>/raw, then writes the run's substitutions, <run-dir>/subst.tsv. Fails (and
# writes no query answers) when the clone or index build fails. A subshell owns cleanup even on early exit;
# its stop failure reaches the language harness independently of the answer judge.
run_language() (
  _run=$2; side_env "$_run"; own_run "$_run" repo; make_side_dirs || exit 1
  mkdir "$_run/repo" && git clone --quiet --no-checkout "$3" "$_run/repo" &&
    git -C "$_run/repo" checkout --quiet --detach "$4" || exit 1
  capture "$_run/raw/index/build.txt" tool index "$_run/repo" || exit 1
  lang_queries "$1" | while IFS= read -r line; do
    old_ifs=$IFS; IFS='	'; set -f; set -- $line; set +f; IFS=$old_ifs
    t=$1; id=$2; shift 2
    capture "$_run/raw/$t/$id.txt" tool query "$_run/repo" "$t" "$@"
  done
  : >"$_run/subst.tsv"
  for pair in "RUN:$_run" "WORK:$PARITY_WORK" "FORK:$PARITY_WORK/fork" "HOME:$HOME"; do
    token="<${pair%%:*}>"; dir=${pair#*:}
    phys=$(cd "$dir" 2>/dev/null && pwd -P) || phys=$dir
    printf '%s\t%s\n%s\t%s\n%s\t%s\n' "$token" "$dir" "$token" "$phys" "$token" "/System/Volumes/Data$phys" >>"$_run/subst.tsv"
  done
)

# golden_hash <dir>: one sha256 over every answer file under <dir> (its path and its bytes), in a fixed order.
golden_hash() {
  (cd "$1" && find . -name '*.txt' | LC_ALL=C sort | xargs shasum -a 256) | shasum -a 256 | cut -c1-64
}

# golden_for <language>: the folder holding the fork's goldens for the language: golden/lang/<language> when it
# holds answers, else LANG_TEST_DIR/golden/<language> when its hash matches golden/lang/outside.tsv. Fails, saying
# why on stderr, when neither does.
golden_for() {
  _in="$PARITY_DIR/golden/lang/$1"; _out="$LANG_TEST_DIR/golden/$1"
  if [ -n "$(find "$_in" -name '*.txt' 2>/dev/null | head -1)" ]; then echo "$_in"; return 0; fi
  _want=$(awk -F '\t' -v l="$1" '$1 == l { print $2 }' "$PARITY_DIR/golden/lang/outside.tsv" 2>/dev/null)
  if [ -n "$_want" ] && [ -d "$_out" ] && [ "$(golden_hash "$_out")" = "$_want" ]; then echo "$_out"; return 0; fi
  echo "lang-harness: $1: no fork golden (in the repo, or at $_out with the hash in outside.tsv)" >&2
  return 1
}

# place_golden <language> <answers-dir>: copies a fork run's normalised answers to where the language's golden
# lives (lang-harness.sh's header gives the rule), removing the answer files of the other place, and keeps
# golden/lang/outside.tsv (language, sha256, KB) in step. A run that left no answers places nothing and keeps the
# language's old golden.
place_golden() {
  _in="$PARITY_DIR/golden/lang/$1"; _out="$LANG_TEST_DIR/golden/$1"; _list="$PARITY_DIR/golden/lang/outside.tsv"
  [ -n "$(find "$2" -name '*.txt' 2>/dev/null | head -1)" ] || { echo "  golden $1: no answers in $2; old golden kept" >&2; return 1; }
  _bytes=$(find "$2" -name '*.txt' -exec cat {} + | wc -c | tr -d ' ')
  _big=$(find "$2" -name '*.txt' -size +256k | head -1)
  for d in "$_in" "$_out"; do [ -d "$d" ] && find "$d" -name '*.txt' -delete; done
  touch "$_list"; awk -F '\t' -v l="$1" '$1 != l' "$_list" >"$_list.new" && mv "$_list.new" "$_list"
  if [ "$_bytes" -le $((max_kb * 1024)) ] && [ -z "$_big" ]; then _dest=$_in; else _dest=$_out; fi
  mkdir -p "$_dest" && cp -R "$2/." "$_dest/"
  if [ "$_dest" = "$_out" ]; then
    printf '%s\t%s\t%s\n' "$1" "$(golden_hash "$_dest")" "$((_bytes / 1024))" >>"$_list"
    LC_ALL=C sort -o "$_list" "$_list"
  fi
  echo "  golden $1: $((_bytes / 1024)) KB in $_dest"
}
