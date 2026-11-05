import fs from 'node:fs';
import path from 'node:path';
import { safe_path } from './safe_path.mjs';
import { archive_read_log } from './archive_read_log.mjs';
import { archive_copy_log } from './archive_copy_log.mjs';

function directoryIdentity(directory) {
  const stat = safe_path(directory);
  if (!stat.isDirectory()) throw new Error(`not an archive directory: ${directory}`);
  return `${stat.dev}:${stat.ino}`;
}

function logNames(state) {
  // Preserve every direct tool log, including rotated logs, not just the two known fork roles.
  return fs.readdirSync(state).filter(name => /\.log(?:\..+)?$/.test(name)).sort();
}

// Called only after confirmed stop. No disposable resource can be removed until every source
// and exclusive copy has been re-read and checked against its complete pre-copy proof.
export function archive_tool_logs(root, checkOwner) {
  try {
    checkOwner();
    const state = path.join(root, 'state');
    if (!safe_path(state, true)) return;
    const stateIdentity = directoryIdentity(state);
    const sourceBoundary = () => {
      checkOwner();
      if (directoryIdentity(state) !== stateIdentity) throw new Error(`state replaced: ${state}`);
    };
    const names = logNames(state);
    const sources = names.map(name => {
      sourceBoundary();
      return { name, proof: archive_read_log(path.join(state, name)) };
    });
    sourceBoundary();
    if (names.length === 0) return; // A clone can fail before any tool has written a log.
    const destination = path.join(root, 'tool-logs');
    if (safe_path(destination, true)) throw new Error(`unowned tool log archive exists: ${destination}`);
    // No recursive mkdir and no on-disk ownership marker: an existing empty folder is unowned too.
    fs.mkdirSync(destination, { mode: 0o700 });
    const destinationIdentity = directoryIdentity(destination);
    const boundary = () => {
      sourceBoundary();
      if (directoryIdentity(destination) !== destinationIdentity) {
        throw new Error(`tool log archive replaced: ${destination}`);
      }
    };
    const copies = sources.map(({ name, proof }) => archive_copy_log(
      path.join(state, name), path.join(destination, name), proof, boundary));
    boundary();
    for (let i = 0; i < sources.length; i++) {
      boundary();
      archive_read_log(path.join(state, sources[i].name), sources[i].proof);
      archive_read_log(path.join(destination, sources[i].name), copies[i]);
    }
    boundary();
    if (JSON.stringify(logNames(state)) !== JSON.stringify(names)) throw new Error('tool log set changed');
    boundary();
  } catch (error) {
    throw new Error(`tool log archive failed; retaining sources and resources: ${error.message}`);
  }
}
