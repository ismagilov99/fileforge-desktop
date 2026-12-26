import { spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { randomUUID } from 'node:crypto';
import { resolve } from 'node:path';

const repositoryRoot = resolve(import.meta.dirname, '..');
const generator = resolve(repositoryRoot, 'scripts/generate-sbom.mjs');

function runGenerator(args) {
  const result = spawnSync(process.execPath, [generator, ...args], {
    cwd: repositoryRoot,
    encoding: 'utf8',
    windowsHide: true,
  });
  if (result.error) throw result.error;
  return result;
}

const missingArgument = runGenerator([]);
if (missingArgument.status !== 2
    || !missingArgument.stderr.includes('Укажи путь вне исходного дерева')) {
  throw new Error(`SBOM generator must reject a missing output path. Exit: ${missingArgument.status}; stderr: ${missingArgument.stderr}`);
}

// A unique path avoids touching an existing user file. The generator must
// reject this destination before invoking npm or creating any artifact.
const forbiddenOutput = resolve(repositoryRoot, `.sbom-path-guard-${process.pid}-${randomUUID()}.json`);
if (existsSync(forbiddenOutput)) throw new Error('Unexpected pre-existing SBOM path-guard test file.');
const insideRepository = runGenerator([forbiddenOutput]);
if (insideRepository.status !== 2
    || !insideRepository.stderr.includes('SBOM output must be outside the repository')) {
  throw new Error(`SBOM generator must reject repository-local output. Exit: ${insideRepository.status}; stderr: ${insideRepository.stderr}`);
}
if (existsSync(forbiddenOutput)) throw new Error('SBOM generator created a repository-local output despite rejecting it.');

console.log('SBOM PATH SAFETY: PASS — missing path and repository-local destination are rejected before npm execution.');
