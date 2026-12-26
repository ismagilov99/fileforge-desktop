import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const sharedCssPath = process.argv[2]
  ? resolve(process.argv[2])
  : fileURLToPath(new URL('../src/style.css', import.meta.url));
const sharedCss = await readFile(sharedCssPath, 'utf8');
// The production check reads both profiles. Explicit test fixtures can pass a
// single combined CSS file so the same parser covers Web and Desktop tokens.
const desktopCss = process.argv[2]
  ? ''
  : await readFile(fileURLToPath(new URL('../src/style.desktop.css', import.meta.url)), 'utf8');

function parseThemeBlocks(css) {
  const web = new Map();
  const desktop = new Map();
  const pattern = /(:root(?:\[data-theme="([^"]+)"\])?|\.desktop-app\[data-theme="([^"]+)"\])\s*\{([^}]*)\}/g;
  for (const match of css.matchAll(pattern)) {
    const selector = match[1];
    const name = match[2] || match[3] || 'orbital';
    const tokens = Object.fromEntries(
      [...match[4].matchAll(/--([a-z0-9-]+)\s*:\s*(#[\da-fA-F]{6})\s*;/g)]
        .map((token) => [token[1], token[2].toLowerCase()]),
    );
    (selector.startsWith('.desktop-app') ? desktop : web).set(name, {
      ...(selector.startsWith('.desktop-app') ? desktop.get(name) : web.get(name)),
      ...tokens,
    });
  }
  return { web, desktop };
}

const { web, desktop } = parseThemeBlocks(`${sharedCss}\n${desktopCss}`);
const profiles = new Map();
for (const [themeName, tokens] of web) {
  profiles.set(`Web/${themeName}`, tokens);
  profiles.set(`Desktop/${themeName}`, { ...tokens, ...(desktop.get(themeName) ?? {}) });
}

function relativeLuminance(hex) {
  const channels = [1, 3, 5].map((offset) => Number.parseInt(hex.slice(offset, offset + 2), 16) / 255);
  const linear = channels.map((value) => value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4);
  return linear[0] * 0.2126 + linear[1] * 0.7152 + linear[2] * 0.0722;
}

function contrastRatio(foreground, background) {
  const [lighter, darker] = [relativeLuminance(foreground), relativeLuminance(background)].sort((a, b) => b - a);
  return (lighter + 0.05) / (darker + 0.05);
}

const textTokens = ['text', 'text-soft', 'muted', 'accent', 'accent-strong', 'danger', 'success', 'warning'];
const backgroundTokens = ['bg', 'bg-elevated', 'surface', 'surface-2'];
const failures = [];
const expectedThemes = new Set(['orbital', 'warm-sand', 'obsidian']);
let checks = 0;

for (const [profileName, tokens] of profiles) {
  for (const foregroundName of textTokens) {
    for (const backgroundName of backgroundTokens) {
      const foreground = tokens[foregroundName];
      const background = tokens[backgroundName];
      if (!foreground || !background) {
        failures.push(`${profileName}: missing --${foregroundName} or --${backgroundName}`);
        continue;
      }
      checks += 1;
      const ratio = contrastRatio(foreground, background);
      if (ratio < 4.5) {
        failures.push(`${profileName}: --${foregroundName} on --${backgroundName} = ${ratio.toFixed(2)}:1 (requires 4.5:1)`);
      }
    }
  }
  for (const backgroundName of ['accent', 'accent-strong']) {
    if (!tokens['accent-ink'] || !tokens[backgroundName]) {
      failures.push(`${profileName}: missing --accent-ink or --${backgroundName}`);
      continue;
    }
    checks += 1;
    const ratio = contrastRatio(tokens['accent-ink'], tokens[backgroundName]);
    if (ratio < 4.5) {
      failures.push(`${profileName}: --accent-ink on --${backgroundName} = ${ratio.toFixed(2)}:1 (requires 4.5:1)`);
    }
  }
}

if (web.size !== expectedThemes.size || [...expectedThemes].some((name) => !web.has(name))) {
  failures.push(`Expected explicit themes ${[...expectedThemes].join(', ')}; parsed ${[...web.keys()].join(', ')}.`);
}
if (desktopCss && (desktop.size !== expectedThemes.size || [...expectedThemes].some((name) => !desktop.has(name)))) {
  failures.push(`Expected Desktop overrides for ${[...expectedThemes].join(', ')}; parsed ${[...desktop.keys()].join(', ')}.`);
}
if (failures.length) {
  process.stderr.write(`Theme contrast check failed (${checks} pairs checked):\n${failures.map((item) => `- ${item}`).join('\n')}\n`);
  process.exitCode = 1;
} else {
  process.stdout.write(`Theme contrast check passed: ${checks} foreground/background pairs across ${profiles.size} Web/Desktop theme profiles (WCAG AA 4.5:1 minimum).\n`);
}
