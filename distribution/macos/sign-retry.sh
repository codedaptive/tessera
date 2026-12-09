#!/bin/bash
# sign-retry.sh: run a codesign command, retrying transient Apple timestamp-service (TSA) failures.
#
# codesign with --timestamp contacts Apple's timestamp service while signing. That service is an
# external dependency and it sometimes blips ("The timestamp service is not available"). Three
# attempts with 10s and 20s backoff turn a blip into seconds; a real signing problem (bad identity,
# locked keychain, missing certificate) fails on every attempt and surfaces within about 30s.
#
# Usage: sign-retry.sh <codesign> [args...]
# Exit: 0 on the first successful attempt; 1 after the third failed attempt.
set -uo pipefail

for attempt in 1 2 3; do
  "$@" && exit 0
  if [ "$attempt" -lt 3 ]; then
    echo "sign-retry: attempt $attempt failed, retrying in $((attempt * 10))s: $1" >&2
    sleep $((attempt * 10))
  fi
done
echo "sign-retry: giving up after 3 attempts: $*" >&2
exit 1
