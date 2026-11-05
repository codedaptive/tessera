// Run one Tessera child under a hang guard. Botlink's raw MCP result is unwrapped here so queries and readiness
// polling share the same transport/error interpretation; raw CLI calls retain their own output and exit code.
import { spawn } from 'node:child_process';

export async function tesseraProcess(dir, args, timeoutMs = Number(process.env.PARITY_CALL_TIMEOUT_S ?? 120) * 1000) {
  if (!Number.isFinite(timeoutMs) || timeoutMs <= 0) throw new Error('call timeout must be positive');
  const result = await new Promise((resolve) => {
    const child = spawn(process.env.TESSERA_BIN, args, { cwd: dir, stdio: ['ignore', 'pipe', 'pipe'] });
    let stdout = '';
    let stderr = '';
    const timer = setTimeout(() => {
      // Only this invocation's child is killed; the daemon and builder are left to daemon --stop.
      child.kill('SIGKILL');
      child.stdout.destroy();
      child.stderr.destroy();
      resolve({ code: 2, stdout: '', stderr: `tessera: ${args.join(' ')} timed out after ${timeoutMs / 1000} s\n`, timedOut: true });
    }, timeoutMs);
    child.stdout.setEncoding('utf8').on('data', (chunk) => { stdout += chunk; });
    child.stderr.setEncoding('utf8').on('data', (chunk) => { stderr += chunk; });
    child.on('error', (error) => {
      clearTimeout(timer);
      resolve({ code: 2, stdout: '', stderr: `tessera: cannot launch: ${error.message}\n`, failed: true });
    });
    child.on('close', (code, signal) => {
      clearTimeout(timer);
      if (signal) {
        resolve({ code: 2, stdout: '', stderr: `tessera: child ended by ${signal}\n`, failed: true });
        return;
      }
      resolve({ code, stdout, stderr });
    });
  });
  if (args[0] !== 'botlink' || result.timedOut || result.failed) return result;
  return unwrap(result);
}

function unwrap(result) {
  if (result.code !== 0 && result.code !== 2) {
    return { code: 2, stdout: '', stderr: `tessera: botlink exited ${result.code}: ${result.stdout.trim()}\n${result.stderr}`, usage: result.code === 64 };
  }
  let answer;
  try {
    answer = JSON.parse(result.stdout);
  } catch (error) {
    return { code: 2, stdout: '', stderr: `tessera: botlink returned bad JSON: ${error.message}\n${result.stderr}` };
  }
  const text = answer?.content?.[0]?.text;
  if (typeof text !== 'string') {
    return { code: 2, stdout: '', stderr: `tessera: botlink result has no content[0].text\n${result.stderr}` };
  }
  return { code: answer.isError === true ? 1 : 0, stdout: text.replace(/\n*$/, '') + '\n', stderr: result.stderr };
}
