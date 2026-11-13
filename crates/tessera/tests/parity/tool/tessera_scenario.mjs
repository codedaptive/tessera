// The Tessera adapter's scenario verbs: answers read from the state dir (jobs, open-dbs [server|builder]), the
// refusal of any other open-dbs role, and the skip of a fresh call. None of them starts a Tessera process. Returns
// null for anything else, which tool/tessera_gate.sh (through tessera_scenario_main.mjs) then hands to
// tool/tessera.sh unchanged.
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';

const done = (stdout) => ({ code: 0, stdout, stderr: '' });
const skip = (reason) => ({ code: 4, stdout: '', stderr: `tessera: skipped: not served: ${reason}\n` });

function read(path) {
  try {
    return readFileSync(path, 'utf8');
  } catch {
    return null;
  }
}

// builder.log job lines (crates/builder/src/builder/format_job_line.rs) without the stamp and the `job ` word,
// in file order, as fork.sh's sed prints them.
function jobs() {
  const log = read(`${process.env.PARITY_STATE}/builder.log`) ?? '';
  const lines = log.split('\n').flatMap((line) => {
    const match = /^\S+ job ((?:start|end) .*)$/.exec(line);
    return match ? [match[1]] : [];
  });
  return done(lines.map((line) => `${line}\n`).join(''));
}

// The pid in <state>/<role>.pid; builder.pid's JSON also carries serverPid and startTime, which are not read.
function pidOf(role) {
  try {
    const pid = JSON.parse(read(`${process.env.PARITY_STATE}/${role}.pid`)).pid;
    return Number.isSafeInteger(pid) && pid > 0 ? pid : null;
  } catch {
    return null;
  }
}

// The tessera.db paths the server or the builder process holds open, from `lsof -Fn` name fields (fork.sh does the
// same). A role other than those two is a usage error (exit 2), answered here so it never reaches tessera.sh.
function openDbs(role = 'server') {
  if (role !== 'server' && role !== 'builder') {
    return { code: 2, stdout: '', stderr: 'tessera: open-dbs takes server or builder\n' };
  }
  const pid = pidOf(role);
  if (pid === null) return done('');
  const listed = spawnSync('lsof', ['-p', String(pid), '-Fn'], { encoding: 'utf8' }).stdout ?? '';
  const paths = listed.split('\n').filter((line) => line.startsWith('n') && line.endsWith('/tessera.db'));
  return done([...new Set(paths.map((line) => line.slice(1)))].sort().map((path) => `${path}\n`).join(''));
}

function wantsFresh(json) {
  try {
    return JSON.parse(json)?.fresh === true;
  } catch {
    return false;
  }
}

export function tesseraScenario([verb, ...args]) {
  switch (verb) {
    case 'jobs':
      return jobs();
    case 'open-dbs':
      return openDbs(args[0]);
    case 'call':
      // S-126: the server lends the fresh-sync handle but no tool waits on it yet, so the adapter skips fresh calls;
      // the skip goes when the tools lane's fresh work order promotes.
      return wantsFresh(args[2]) ? skip('fresh') : null;
    default:
      return null;
  }
}
