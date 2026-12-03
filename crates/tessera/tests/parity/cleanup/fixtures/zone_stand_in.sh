#!/bin/sh
# Stand-in for the harness's Rust steps: the sandbox's fake ccjin runs it with harness_<step> for each
# `ccjin run --live tessera-parity-<step>`. harness_normalise copies the raw answers into PARITY_OUT.
# harness_lang judges PARITY_OUTCOMES the way judge_lang_run does for the states these cases produce: answered
# passes, no-location and no-sample are skipped, any other state (index-failed, a failed stop) fails. Its exit is
# non-zero when a language failed.
case "$1" in
  harness_normalise*)
    cp -R "$PARITY_RAW/." "$PARITY_OUT/" || exit 1
    echo "parity: normalised $(find "$PARITY_RAW" -name '*.txt' | wc -l | tr -d ' ') answers from $PARITY_RAW into $PARITY_OUT" ;;
  harness_lang*)
    p=0; f=0; s=0
    tab=$(printf '\t')
    while IFS=$tab read -r lang state _indexed _raw _out _subst _left; do
      case "$state" in
        answered) p=$((p + 1)); echo "lang $lang: passed" ;;
        no-location|no-sample) s=$((s + 1)); echo "lang $lang: skipped ($state)" ;;
        *) f=$((f + 1)); echo "lang $lang: failed ($state)" ;;
      esac
    done <"$PARITY_OUTCOMES"
    echo "lang-samples: $p passed, $f failed, $s skipped ($((p + f + s)) languages)"
    [ "$f" -eq 0 ] ;;
esac
