// Poll status from the corpus clone until it is ready. The ready deadline is taken once, before the first call,
// which is always made. Each call keeps its own hang guard (PARITY_CALL_TIMEOUT_S), never cut to the deadline, so
// a ready answer is accepted even when its call ends past the deadline. After a not-ready answer the loop gives up
// at the deadline, else waits the poll interval cut to the time left, and checks the deadline again before the
// next call. The status header proves ready.
// PARITY_READY_CLOCK_FILE supplies test-only seconds instead of real time, and a wait advances that file instead
// of sleeping, following the logical-clock seam in S-50 (/Users/bob/devlop/team-tessera/team/settled.md);
// unreadable or non-numeric clock files are errors.
import { readFileSync, writeFileSync } from 'node:fs';
import { performance } from 'node:perf_hooks';
import { setTimeout as delay } from 'node:timers/promises';
import { tesseraProcess } from './tessera_process.mjs';

export async function tesseraIndex(dir) {
  const timeoutS = Number(process.env.PARITY_READY_TIMEOUT_S ?? 1200);
  const pollS = Number(process.env.PARITY_READY_POLL_S ?? 2);
  const callMs = Number(process.env.PARITY_CALL_TIMEOUT_S ?? 120) * 1000;
  if (![timeoutS, pollS, callMs].every((value) => Number.isFinite(value) && value > 0)) {
    throw new Error('readiness and call bounds must be positive');
  }
  try {
    const deadline = now() + timeoutS;
    let last = 'no answer';
    while (true) {
      const result = await tesseraProcess(dir, ['botlink', 'call', 'status', JSON.stringify({ projectPath: dir })], callMs);
      if (result.code === 0 && result.stdout.startsWith('**CodeGraph Status**')) return result;
      if (result.usage) return { ...result, code: 1 };
      // A transport failure is not an answer; keep the last text actually returned by status.
      if (result.stdout) last = result.stdout.split('\n')[0];
      const left = deadline - now();
      if (left <= 0) break;
      await wait(Math.min(pollS, left));
      if (now() >= deadline) break;
    }
    return { code: 1, stdout: '', stderr: `tessera: index not ready after ${timeoutS} s; last answer: ${last}\n` };
  } catch (error) {
    return { code: 1, stdout: '', stderr: `tessera: index: ${error.message}\n` };
  }
}

function now() {
  if (process.env.PARITY_READY_CLOCK_FILE === undefined) return performance.now() / 1000;
  const raw = readFileSync(process.env.PARITY_READY_CLOCK_FILE, 'utf8').trim();
  if (raw === '' || !Number.isFinite(Number(raw))) {
    throw new Error('PARITY_READY_CLOCK_FILE must contain a finite number of seconds');
  }
  return Number(raw);
}

async function wait(seconds) {
  if (process.env.PARITY_READY_CLOCK_FILE === undefined) return delay(seconds * 1000);
  writeFileSync(process.env.PARITY_READY_CLOCK_FILE, `${now() + seconds}\n`);
}
