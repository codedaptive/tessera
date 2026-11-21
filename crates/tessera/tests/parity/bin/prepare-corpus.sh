#!/bin/sh
# Makes PARITY_WORK/corpus, the local cache every run clones its throwaway corpus from: a clone of CORPUS_SOURCE
# (or, when that path is missing or lacks the commit, CORPUS_URL) that holds CORPUS_COMMIT. Does nothing when the
# cache already holds the commit.
# The fetch runs with auto maintenance off: no background run holds objects/maintenance.lock while a run clones it.
set -eu
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
. "$PARITY_DIR/harness.conf"
dest="$PARITY_WORK/corpus"
mkdir -p "$PARITY_WORK"
if git -C "$dest" cat-file -e "$CORPUS_COMMIT^{commit}" 2>/dev/null; then
  echo "prepare-corpus: $dest holds $CORPUS_COMMIT"
  exit 0
fi
if [ ! -d "$dest/.git" ]; then
  if git -C "$CORPUS_SOURCE" cat-file -e "$CORPUS_COMMIT^{commit}" 2>/dev/null; then
    git clone --quiet --no-checkout "$CORPUS_SOURCE" "$dest"
  else
    git clone --quiet --no-checkout "$CORPUS_URL" "$dest"
  fi
fi
git -C "$dest" cat-file -e "$CORPUS_COMMIT^{commit}" 2>/dev/null || git -C "$dest" -c maintenance.auto=false -c gc.auto=0 fetch --quiet origin "$CORPUS_COMMIT"
git -C "$dest" cat-file -e "$CORPUS_COMMIT^{commit}" || { echo "prepare-corpus: $CORPUS_COMMIT not found" >&2; exit 1; }
echo "prepare-corpus: $dest holds $CORPUS_COMMIT"
