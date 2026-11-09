#!/bin/sh
# Compare exposes the selected paths; other targets use cleanup's stand-in.
case "$1" in
  harness_compare*)
    echo "left $PARITY_LEFT"
    echo "right $PARITY_RIGHT" ;;
  *) exec sh "$0.cleanup" "$@" ;;
esac
