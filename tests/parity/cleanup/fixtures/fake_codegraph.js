// A stand-in for the fork's CLI in the cleanup regression. `hold <role> <state> <mode>` is a long-lived process that
// writes <state>/<role>.pid as the fork's machine server and builder do; mode `respond` exits on SIGTERM and `ignore`
// does not. The real launch shapes (`serve --mcp`, and builder/main.js without arguments) use the inherited
// CODEGRAPH_STATE_DIR too. `daemon --stop` answers success and stops nothing: a successful call proves nothing.
'use strict';
const fs = require('fs');
const path = require('path');

const [verb, ...args] = process.argv.slice(2);
if (verb === 'daemon') process.exit(0);
let [role, state, mode] = args;
if (verb === 'serve' || (verb === undefined && path.basename(__filename) === 'main.js')) {
  role = verb === 'serve' ? 'server' : 'builder';
  state = process.env.CODEGRAPH_STATE_DIR;
  mode = 'respond';
} else if (verb !== 'hold') process.exit(2);
if (mode === 'ignore') process.on('SIGTERM', () => {});
fs.writeFileSync(path.join(state, `${role}.pid`), JSON.stringify({ pid: process.pid }));
setInterval(() => {}, 1000);
