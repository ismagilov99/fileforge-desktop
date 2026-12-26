import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';

const root = new URL('../', import.meta.url);
const checker = fileURLToPath(new URL('./check-theme-contrast.mjs', import.meta.url));
const sharedCssPath = fileURLToPath(new URL('../src/style.css', import.meta.url));
const desktopCssPath = fileURLToPath(new URL('../src/style.desktop.css', import.meta.url));
const sharedCss = await readFile(sharedCssPath, 'utf8');
const desktopCss = await readFile(desktopCssPath, 'utf8');
const combinedCss = `${sharedCss}\n${desktopCss}`;
if (!sharedCss.includes('--muted: #6f6555;')) {
  throw new Error('Expected Web Warm Sand muted token was not found; fixture is stale.');
}
if (!desktopCss.includes('--muted: #6b6154;')) {
  throw new Error('Expected Desktop Warm Sand muted token was not found; fixture is stale.');
}

const tempDirectory = await mkdtemp(join(tmpdir(), 'fileforge-theme-contrast-'));
function run(css, name) {
  const path = join(tempDirectory, name);
  return writeFile(path, css, 'utf8').then(() => spawnSync(process.execPath, [checker, path], {
    cwd: fileURLToPath(root), encoding: 'utf8', timeout: 10_000,
  }));
}
try {
  const baseline = await run(combinedCss, 'style-baseline.css');
  if (baseline.error) throw baseline.error;
  if (baseline.status !== 0) throw new Error(`Combined Web/Desktop theme baseline failed.\n${baseline.stdout}\n${baseline.stderr}`);

  const webRegression = await run(combinedCss.replace('--muted: #6f6555;', '--muted: #ffffff;'), 'style-web-regressed.css');
  if (webRegression.error) throw webRegression.error;
  if (webRegression.status !== 1 || !webRegression.stderr.includes('Web/warm-sand') || !webRegression.stderr.includes('requires 4.5:1')) {
    throw new Error(`Contrast checker did not reject a low-contrast Web token.\n${webRegression.stderr}`);
  }

  const desktopRegression = await run(combinedCss.replace('--muted: #6b6154;', '--muted: #ffffff;'), 'style-desktop-regressed.css');
  if (desktopRegression.error) throw desktopRegression.error;
  if (desktopRegression.status !== 1 || !desktopRegression.stderr.includes('Desktop/warm-sand') || !desktopRegression.stderr.includes('requires 4.5:1')) {
    throw new Error(`Contrast checker did not reject a low-contrast Desktop token.\n${desktopRegression.stderr}`);
  }

  process.stdout.write('Theme contrast regression: PASS — baseline succeeds; deliberately regressed Web and Desktop tokens are both rejected.\n');
} finally {
  await rm(tempDirectory, { recursive: true, force: true });
}
