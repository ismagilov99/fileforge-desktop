export function setupTabs(): void {
  const tabList = document.querySelector<HTMLElement>('.tabs');
  const tabs = Array.from(document.querySelectorAll<HTMLButtonElement>('.tab'));
  if (!tabList || tabs.length === 0) return;

  // The navigation is vertical in the desktop workspace and horizontal on
  // compact screens. Keep the ARIA orientation and arrow-key behavior aligned
  // with the actual layout rather than relying on the tablist default.
  const compactLayout = window.matchMedia('(max-width: 700px)');
  const syncOrientation = () => {
    tabList.setAttribute('aria-orientation', compactLayout.matches ? 'horizontal' : 'vertical');
  };
  syncOrientation();
  if (typeof compactLayout.addEventListener === 'function') compactLayout.addEventListener('change', syncOrientation);
  else compactLayout.addListener(syncOrientation);

  const activate = (name: string, focus = false) => {
    for (const tab of tabs) {
      const active = tab.dataset['tab'] === name;
      tab.classList.toggle('active', active);
      tab.setAttribute('aria-selected', String(active));
      tab.tabIndex = active ? 0 : -1;
      if (active && focus) tab.focus();
    }
    for (const panel of document.querySelectorAll<HTMLElement>('.panel')) {
      const active = panel.id === `panel-${name}`;
      panel.classList.toggle('active', active);
      panel.hidden = !active;
    }
  };

  tabs.forEach((tab, index) => {
    tab.addEventListener('click', () => activate(tab.dataset['tab'] ?? 'images'));
    tab.addEventListener('keydown', (event: KeyboardEvent) => {
      const nextKeys = compactLayout.matches
        ? ['ArrowRight', 'ArrowLeft', 'Home', 'End']
        : ['ArrowDown', 'ArrowUp', 'Home', 'End'];
      if (!nextKeys.includes(event.key)) return;
      event.preventDefault();
      const next = event.key === 'Home' ? 0 : event.key === 'End' ? tabs.length - 1
        : compactLayout.matches
          ? event.key === 'ArrowRight' ? (index + 1) % tabs.length : (index - 1 + tabs.length) % tabs.length
          : event.key === 'ArrowDown' ? (index + 1) % tabs.length : (index - 1 + tabs.length) % tabs.length;
      activate(tabs[next]!.dataset['tab'] ?? 'images', true);
    });
  });
}
