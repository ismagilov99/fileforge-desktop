import { expect, test, type Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';

const TAB_NAMES = ['Изображения', 'Текст в файл', 'Архиватор', 'Объединение', 'SHA-256'] as const;

async function expectNoSeriousA11yViolations(page: Page, context: string) {
  const results = await new AxeBuilder({ page }).analyze();
  const serious = results.violations.filter((violation) => ['critical', 'serious'].includes(violation.impact ?? ''));
  expect(serious, `${context}: ${serious.map((item) => `${item.id}: ${item.help}`).join('\n')}`).toEqual([]);
}

test('main view has no automatically detectable serious accessibility violations', async ({ page }) => {
  await page.goto('/');
  await expectNoSeriousA11yViolations(page, 'initial view');
});

test('all five tabs expose consistent tab/tabpanel relationships', async ({ page }) => {
  await page.goto('/');
  const tabs = page.getByRole('tab');
  await expect(tabs).toHaveCount(TAB_NAMES.length);

  for (const tab of await tabs.all()) {
    const tabId = await tab.getAttribute('id');
    const panelId = await tab.getAttribute('aria-controls');
    if (!tabId || !panelId) throw new Error('Every tab must identify its tabpanel and own ID.');
    const panel = page.locator(`#${panelId}`);
    await expect(panel).toHaveAttribute('role', 'tabpanel');
    await expect(panel).toHaveAttribute('aria-labelledby', tabId);
  }
  await expect(page.getByRole('tab', { selected: true })).toHaveCount(1);
});

test('tabs follow ARIA orientation for desktop and compact keyboard navigation', async ({ page }) => {
  await page.goto('/');
  const tabList = page.getByRole('tablist', { name: 'Инструменты' });
  const imagesTab = page.getByRole('tab', { name: 'Изображения' });
  const hashTab = page.getByRole('tab', { name: 'SHA-256' });

  await expect(tabList).toHaveAttribute('aria-orientation', 'vertical');
  await imagesTab.focus();
  await page.keyboard.press('ArrowUp');
  await expect(hashTab).toHaveAttribute('aria-selected', 'true');
  await expect(page.getByRole('tabpanel', { name: /SHA-256/ })).toBeVisible();
  await page.keyboard.press('ArrowDown');
  await expect(imagesTab).toHaveAttribute('aria-selected', 'true');
  await page.keyboard.press('End');
  await expect(hashTab).toHaveAttribute('aria-selected', 'true');
  await page.keyboard.press('Home');
  await expect(imagesTab).toHaveAttribute('aria-selected', 'true');

  await page.setViewportSize({ width: 640, height: 800 });
  await expect(tabList).toHaveAttribute('aria-orientation', 'horizontal');
  await imagesTab.focus();
  await page.keyboard.press('ArrowLeft');
  await expect(hashTab).toHaveAttribute('aria-selected', 'true');
  await page.keyboard.press('ArrowRight');
  await expect(imagesTab).toHaveAttribute('aria-selected', 'true');
  await expect(page.getByRole('tab', { selected: true })).toHaveCount(1);
});

test('web profile does not expose desktop-only native folder controls', async ({ page }) => {
  await page.goto('/');
  await expect(page.locator('#desktopOpenFolder')).toBeHidden();
  await expect(page.locator('#directoryInspector')).toBeHidden();
});

test('native directory manifest has list semantics without a noisy live region', async ({ page }) => {
  await page.goto('/');
  const entries = page.locator('#directoryEntries');
  await expect(entries).toHaveAttribute('role', 'list');
  await expect(entries).toHaveAttribute('aria-label', 'Записи выбранной папки');
  await expect(entries).not.toHaveAttribute('aria-live', /.+/);
});

test('browser branding uses the optimized app icon and installed favicon variants', async ({ page }) => {
  await page.goto('/');
  const brandImage = page.locator('.brand-mark img');
  await expect(brandImage).toBeVisible();
  await expect.poll(() => brandImage.evaluate((image) => (image as HTMLImageElement).naturalWidth)).toBe(128);
  await expect(page.locator('link[rel="icon"]')).toHaveCount(2);
  await expect(page.locator('link[rel="apple-touch-icon"]')).toHaveAttribute('href', './apple-touch-icon.png');
  for (const asset of ['./favicon.ico', './favicon-32x32.png', './apple-touch-icon.png']) {
    const response = await page.request.get(new URL(asset, page.url()).toString());
    expect(response.ok(), `${asset} should resolve`).toBeTruthy();
  }
});

test('every feature panel has no automatically detectable serious accessibility violations', async ({ page }) => {
  await page.goto('/');
  for (const name of TAB_NAMES) {
    await page.getByRole('tab', { name }).click();
    await expect(page.getByRole('tabpanel', { name: new RegExp(name, 'i') })).toBeVisible();
    await expectNoSeriousA11yViolations(page, name);
  }
});

test('every progressbar has an accessible name and explicit range', async ({ page }) => {
  await page.goto('/');
  const progressbars = page.getByRole('progressbar', { includeHidden: true });
  const count = await progressbars.count();
  expect(count).toBeGreaterThan(0);
  for (const progressbar of await progressbars.all()) {
    await expect(progressbar).toHaveAttribute('aria-label', /.+/);
    await expect(progressbar).toHaveAttribute('aria-valuemin', '0');
    await expect(progressbar).toHaveAttribute('aria-valuemax', '100');
  }
});

test('theme preference persists after reload', async ({ page }) => {
  await page.goto('/');
  const theme = page.getByRole('combobox', { name: 'Тема интерфейса' });
  await theme.selectOption('warm-sand');
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'warm-sand');
  await page.reload();
  await expect(page.getByRole('combobox', { name: 'Тема интерфейса' })).toHaveValue('warm-sand');
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'warm-sand');
});

test('forced-colors mode preserves a visible system focus outline', async ({ page }) => {
  await page.goto('/');
  await page.emulateMedia({ forcedColors: 'active' });
  await page.keyboard.press('Tab'); // skip link
  await page.keyboard.press('Tab'); // brand link
  await page.keyboard.press('Tab'); // theme selector
  const theme = page.getByRole('combobox', { name: 'Тема интерфейса' });
  await expect(theme).toBeFocused();
  const outlineWidth = await theme.evaluate((element) => Number.parseFloat(getComputedStyle(element).outlineWidth));
  expect(outlineWidth).toBeGreaterThanOrEqual(2);
});

test('reduced-motion preference limits panel transition duration', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('/');
  const duration = await page.locator('#panel-images').evaluate((element) => getComputedStyle(element).animationDuration);
  expect(Number.parseFloat(duration)).toBeLessThanOrEqual(0.00001);
});

test('skip link is the first keyboard target and reaches the main landmark', async ({ page }) => {
  await page.goto('/');
  await page.keyboard.press('Tab');
  const skipLink = page.getByRole('link', { name: 'Перейти к инструментам' });
  await expect(skipLink).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(page.locator('#appMain')).toBeFocused();
});

test('refuses to initialize inside a framed page', async ({ page }) => {
  await page.goto('about:blank');
  await page.setContent('<iframe title="embedded FileForge" src="http://127.0.0.1:4173/"></iframe>');
  const embeddedApp = page.frameLocator('iframe').locator('#app');
  await expect(embeddedApp).toContainText('нельзя открыть внутри встроенного окна');
});
