#!/bin/sh
# Test-only ps stand-in for the stop-diagnostics tests; the free path never uses it. Every call appends its arguments
# (pid and ps flags only) as one line to $SNAP_DIAG_DIR/calls. Mode canned prints $SNAP_DIAG_DIR/stdout and stderr and
# exits with $SNAP_DIAG_DIR/status. Mode timeout runs past the 2 s cap; exec makes the kill reach sleep itself. Mode
# target gives the canned answer only to lookups of $SNAP_DIAG_FAIL_PID, and only once $SNAP_DIAG_MARK exists; every
# other lookup execs the real ps.
printf 'call %s\n' "$*" >> "$SNAP_DIAG_DIR/calls"
case "$SNAP_DIAG_MODE" in
  timeout) exec sleep 30 ;;
  target)
    case " $* " in
      *" -p $SNAP_DIAG_FAIL_PID "*) [ -e "$SNAP_DIAG_MARK" ] || exec /bin/ps "$@" ;;
      *) exec /bin/ps "$@" ;;
    esac ;;
esac
cat "$SNAP_DIAG_DIR/stdout"
cat "$SNAP_DIAG_DIR/stderr" >&2
exit "$(cat "$SNAP_DIAG_DIR/status")"
