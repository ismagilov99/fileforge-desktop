import { spawnSync } from 'node:child_process';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const scriptPath = resolve(dirname(fileURLToPath(import.meta.url)), 'test-processing-core.mjs');
const [major, minor] = process.versions.node.split('.').map(Number);

// Node 22.6–22.17 and Node 23.0–23.5 need the experimental flag.
// Node 22.18+, 23.6+ and all later majors enable type stripping by default;
// Node 24.12+ has it marked stable. Avoid the legacy flag on pinned Node 24.
const supportsDefaultTypeStripping = major >= 24
  || (major === 23 && minor >= 6)
  || (major === 22 && minor >= 18);
const supportsExperimentalTypeStripping = (major === 22 && minor >= 6 && minor < 18)
  || (major === 23 && minor < 6);
if (!supportsDefaultTypeStripping && !supportsExperimentalTypeStripping) {
  throw new Error(`Node ${process.versions.node} cannot run the TypeScript harness; use Node 22.6+ or the pinned Node 24.22.3+.`);
}
const needsExperimentalFlag = !supportsDefaultTypeStripping;
const args = [
  ...(needsExperimentalFlag ? ['--experimental-strip-types'] : []),
  scriptPath,
];

const result = spawnSync(process.execPath, args, {
  cwd: resolve(dirname(fileURLToPath(import.meta.url)), '..'),
  stdio: 'inherit',
  windowsHide: true,
});

if (result.error) {
  throw new Error(`Could not launch the processing-core regression harness: ${result.error.message}`, {
    cause: result.error,
  });
}

if (result.signal) {
  throw new Error(`Processing-core regression harness terminated by signal ${result.signal}.`);
}

process.exitCode = result.status ?? 1;
