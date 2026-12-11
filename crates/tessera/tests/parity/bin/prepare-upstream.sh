#!/bin/sh
# Installs upstream's CLI, the npm release @colbymchenry/codegraph@UPSTREAM_VERSION, in PARITY_WORK/upstream for the
# 80-session measure. The package is an untrusted download: it gets its own folder, npm installs it with
# --ignore-scripts, and nothing runs from inside that folder (the version check reads its package.json by path).
# A minimal private package.json is written there first, so the folder is an npm project of its own. npm's cache is
# PARITY_WORK/npm-cache, so the install writes nothing under ~/.npm.
# A finished install leaves PARITY_WORK/upstream/.parity-installed holding the version; a second call with the same
# version does nothing. The install log is PARITY_WORK/upstream-install.log.
set -eu
PARITY_DIR=$(cd "$(dirname "$0")/.." && pwd)
. "$PARITY_DIR/harness.conf"
dest="$PARITY_WORK/upstream"
if [ "$(cat "$dest/.parity-installed" 2>/dev/null)" = "$UPSTREAM_VERSION" ]; then
  echo "prepare-upstream: upstream $UPSTREAM_VERSION already installed at $dest"
  exit 0
fi
mkdir -p "$dest"
echo '{"name":"parity-upstream","private":true}' >"$dest/package.json"
log="$PARITY_WORK/upstream-install.log"
npm install --prefix "$dest" --cache "$PARITY_WORK/npm-cache" --ignore-scripts --no-audit --no-fund --no-save "@colbymchenry/codegraph@$UPSTREAM_VERSION" >"$log" 2>&1 || {
  echo "prepare-upstream: the install failed; last lines of $log:" >&2
  tail -20 "$log" >&2
  exit 1
}
pkg="$dest/node_modules/@colbymchenry/codegraph"
got=$(node -p 'require(require("path").resolve(process.argv[1])).version' "$pkg/package.json" 2>/dev/null) || got="unreadable"
[ "$got" = "$UPSTREAM_VERSION" ] || { echo "prepare-upstream: $pkg/package.json has version $got, not $UPSTREAM_VERSION" >&2; exit 1; }
[ -f "$pkg/npm-shim.js" ] || { echo "prepare-upstream: $pkg/npm-shim.js is missing" >&2; exit 1; }
echo "$UPSTREAM_VERSION" >"$dest/.parity-installed"
echo "prepare-upstream: installed @colbymchenry/codegraph@$UPSTREAM_VERSION ($UPSTREAM_COMMIT) at $dest"
