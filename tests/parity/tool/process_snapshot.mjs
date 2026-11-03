import fs from 'node:fs';
import { execFileSync } from 'node:child_process';
import { stop_budget } from './stop_budget.mjs';

const darwin = process.platform === 'darwin';
// One ps row: lstart (five words in the C locale), uid, stat, then on Darwin the command with its
// appended environment, kept whole so the fixed prefix never splits or exposes the tail.
const ROW = /^\s*((?:\S+\s+){4}\S+)\s+(\d+)\s+([A-Z]\S*)(?:\s+([\s\S]*))?$/;

function alive(pid) {
  try {
    process.kill(pid, 0);
    return true;
  } catch (error) {
    if (error.code === 'ESRCH') return false;
    throw error;
  }
}

function ps(pid, budget) {
  const columns = darwin ? ['lstart', 'uid', 'stat', 'command'] : ['lstart', 'uid', 'stat'];
  const text = execFileSync('ps', [darwin ? '-Eww' : '-ww', '-p', String(pid), ...columns.flatMap(column => ['-o', `${column}=`])], {
    encoding: 'utf8',
    timeout: budget(2000),
    killSignal: 'SIGKILL',
    stdio: ['ignore', 'pipe', 'pipe'],
    env: { ...process.env, LC_ALL: 'C', TZ: 'UTC0' },
  });
  budget();
  return text.trim();
}

function command(pid, tail) {
  if (process.platform === 'linux') {
    return {
      args: fs.readFileSync(`/proc/${pid}/cmdline`, 'utf8').split('\0').filter(Boolean),
      env: fs.readFileSync(`/proc/${pid}/environ`, 'utf8').split('\0').filter(Boolean),
    };
  }
  if (!darwin) throw new Error(`unsupported process inspection: ${process.platform}`);
  // ps appends the environment after argv. Expected long-lived commands have no KEY=value
  // positional arguments; ambiguous whitespace in resource paths is rejected by the identity check.
  const boundary = tail.search(/ [A-Za-z_][A-Za-z0-9_]*=/);
  return {
    args: (boundary < 0 ? tail : tail.slice(0, boundary)).split(/\s+/).filter(Boolean),
    env: boundary < 0 ? [] : tail.slice(boundary + 1).split(/\s(?=[A-Za-z_][A-Za-z0-9_]*=)/),
  };
}

// Darwin gets birth, uid, state and command from one ps run. Linux adds /proc birth ticks and
// command/environment reads; paired observations must agree before an identity can be returned.
function observe(pid, budget) {
  const row = ROW.exec(ps(pid, budget));
  if (!row) throw new Error(`unreadable process row for ${pid}`);
  const birth = process.platform === 'linux'
    ? fs.readFileSync(`/proc/${pid}/stat`, 'utf8').split(') ').pop().split(' ')[19]
    : '';
  const zombie = row[3].startsWith('Z');
  return {
    stamp: `${row[1].split(/\s+/).join(' ')} ${row[2]}:${birth}`,
    uid: Number(row[2]),
    zombie,
    details: zombie ? null : command(pid, row[4] ?? ''),
  };
}

function consistent(previous, current, pid) {
  if (previous !== undefined && previous !== current) throw new Error(`inconsistent process identity: ${pid}`);
  return current;
}

// Two complete observations must agree on birth, uid, command and environment; evidence spans
// both attempts, so a retry can only confirm the first attempt's observations, never replace them.
function inspect(pid, budget, evidence, trace) {
  let seen;
  for (const phase of ['first observation', 'second observation']) {
    trace.phase = phase;
    seen = observe(pid, budget);
    evidence.stamp = consistent(evidence.stamp, seen.stamp, pid);
    if (seen.zombie) return { kind: 'gone' };
    evidence.command = consistent(evidence.command, JSON.stringify(seen.details), pid);
  }
  budget();
  if (!seen.details.args.length) throw new Error(`empty command for ${pid}`);
  return { kind: 'live', stamp: seen.stamp, uid: seen.uid, ...seen.details };
}

// A timeout gets one entirely fresh attempt; partial evidence can only reject an inconsistency,
// never supply the returned identity.
function attempts(pid, budget, trace) {
  const evidence = {};
  for (trace.attempt = 1; trace.attempt <= 2; trace.attempt++) {
    trace.phase = 'liveness check';
    budget();
    if (!alive(pid)) return { kind: 'gone' };
    try {
      return inspect(pid, budget, evidence, trace);
    } catch (error) {
      budget();
      if (error.code === 'ETIMEDOUT' && trace.attempt === 1) continue;
      if ((error.status === 1 || error.code === 'ENOENT' || error.code === 'ESRCH') && !alive(pid)) {
        return { kind: 'gone' };
      }
      throw error;
    }
  }
}

function remaining(budget) {
  try {
    return budget();
  } catch {
    return 0;
  }
}

// A failure names where it stopped and what budget was left; never the command or environment.
export function process_snapshot(pid, budget = stop_budget()) {
  const trace = { began: performance.now() };
  try {
    return attempts(pid, budget, trace);
  } catch (error) {
    const elapsed = Math.round(performance.now() - trace.began);
    error.message += ` [pid ${pid}, ${trace.phase}, attempt ${trace.attempt}/2, ${elapsed} ms in this lookup, ${remaining(budget)} ms of stop budget left]`;
    throw error;
  }
}
