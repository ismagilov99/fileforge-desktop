import { LIMITS } from '../core/config';
import { state } from './state';
import { $ } from './dom';
import { isFileForgeDesktop } from '../platform/native';

export type FileForgeTheme = 'orbital' | 'warm-sand' | 'obsidian';

const THEME_COLORS: Record<FileForgeTheme, string> = {
  orbital: '#101a2a',
  'warm-sand': '#f4f0e5',
  obsidian: '#17191d',
};

const DESKTOP_THEME_COLORS: Record<FileForgeTheme, string> = {
  orbital: '#0b0f1a',
  'warm-sand': '#f1ede2',
  obsidian: '#070a0e',
};

function normalizeSavedTheme(value: string | null): FileForgeTheme {
  // Migrate old browser preferences without resetting a user's chosen mode.
  if (value === 'light' || value === 'warm-sand') return 'warm-sand';
  if (value === 'dark' || value === 'obsidian') return 'obsidian';
  return 'orbital';
}

export function setupTheme(): void {
  let saved: string | null = null;
  try {
    saved = localStorage.getItem(LIMITS.preferences.storageKey);
  } catch {
    // Storage is optional; Orbital remains a deterministic default.
  }
  state.theme = normalizeSavedTheme(saved);
  const select = $('themeSelect') as HTMLSelectElement;
  select.value = state.theme;

  const applyTheme = () => {
    document.documentElement.dataset['theme'] = state.theme;
    const themeColor = isFileForgeDesktop() ? DESKTOP_THEME_COLORS[state.theme] : THEME_COLORS[state.theme];
    document.querySelector('meta[name="theme-color"]')?.setAttribute('content', themeColor);
    document.querySelector('meta[name="color-scheme"]')?.setAttribute('content', state.theme === 'warm-sand' ? 'light' : 'dark');
  };

  select.addEventListener('change', () => {
    const next = select.value;
    if (next !== 'orbital' && next !== 'warm-sand' && next !== 'obsidian') {
      select.value = state.theme;
      return;
    }
    state.theme = next;
    try {
      localStorage.setItem(LIMITS.preferences.storageKey, state.theme);
    } catch {
      // Storage is optional and must not block the interface.
    }
    applyTheme();
  });
  applyTheme();
}
