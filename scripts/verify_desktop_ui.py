#!/usr/bin/env python3
"""Static checks for FileForge Desktop/Web visual profile separation."""
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
checks = []
def check(condition: bool, message: str) -> None:
    checks.append((condition, message))

template = (ROOT / 'src/ui/template.ts').read_text(encoding='utf-8')
main = (ROOT / 'src/main.ts').read_text(encoding='utf-8')
web_css = (ROOT / 'src/style.css').read_text(encoding='utf-8')
desktop_css = (ROOT / 'src/style.desktop.css').read_text(encoding='utf-8')
help_src = (ROOT / 'src/ui/tool-help.ts').read_text(encoding='utf-8')
shell_src = (ROOT / 'src/ui/desktop-shell.ts').read_text(encoding='utf-8')
drop_src = (ROOT / 'src/ui/dom.ts').read_text(encoding='utf-8')
theme_src = (ROOT / 'src/ui/theme.ts').read_text(encoding='utf-8')

check('Орбитальная' in template and 'Тёплый песок' in template and 'Обсидиан' in template,
      'all three theme labels are Russian')
check(all(f'data-tool-help="{name}"' in template for name in ('images', 'text', 'archive', 'merge', 'hash')),
      'every real tool has a separate question-mark help control')
check('dialog.showModal()' in help_src and 'aria-haspopup' in help_src and 'GUIDES' in help_src
      and "querySelector<HTMLButtonElement>('.tool-help[data-tool-help]')" in help_src
      and "button.addEventListener('click'" in help_src,
      'help binds working accessible dialogs to the visible static question-mark buttons')
check('initDesktopShell();' in main and 'initWebShell();' in main,
      'Desktop and Web profiles initialize separate shells')
check("document.documentElement.classList.add('desktop-app')" in main
      and "await import('./style.desktop.css')" in main,
      'Desktop-only CSS is dynamically loaded after the Tauri runtime class is set')
check('.desktop-app .workspace' in desktop_css and 'grid-template-columns: 252px minmax(0, 1fr) 328px' in desktop_css,
      'Desktop gets the three-panel workspace')
check('.workspace {' not in web_css and '.desktop-app' not in web_css and '.tool-help' not in web_css,
      'shared Web stylesheet contains no Desktop workspace overrides')
check("intro.after(tabs)" in shell_src and "sidebar.hidden = true" in shell_src
      and "item.replaceWith(tab)" in shell_src and "if (desktopProfile) initToolHelp()" in main,
      'Web keeps the original flat single-column tab strip and does not initialize Desktop help controls')
check("section.append(control)" in shell_src and "#imageSettings" in shell_src and "#archiveSettings" in shell_src,
      'right inspector moves actual settings controls instead of cloning fake controls')
check('lockDesktopInspectorControls' in main and 'panel.hidden = false' in shell_src
      and 'control.disabled = true' in shell_src,
      'Desktop inspector exposes real options as visible but read-only until native engines are accepted')
check('Output Broker' in shell_src and 'initDirectoryInspector' not in shell_src
      and 'физические пределы диска и файловой системы сохраняются' in shell_src,
      'inspector explains the real write gate and separates app quotas from physical capacity')
check('if (isFileForgeDesktop())' in drop_src and "zone.classList.add('dropzone-disabled')" in drop_src
      and 'event.stopPropagation()' in drop_src and 'return;' in drop_src,
      'Desktop drop zones reject drag-and-drop before files enter the browser Blob pipeline')
check("{ tool: 'hash', selector:" not in shell_src,
      'SHA-256 stays in the central workspace instead of being moved wholesale into the settings inspector')
check('DESKTOP_THEME_COLORS' in theme_src and 'isFileForgeDesktop() ? DESKTOP_THEME_COLORS' in theme_src,
      'Desktop theme-color metadata matches its separately calibrated palette')
check("'imageRun', 'textRun', 'archiveRun', 'mergeRun'" in main,
      'Desktop output operations remain fail-closed')
check('DESKTOP_PROFILE ? desktopCapacityHint' in template and 'LIMITS.image.maxFiles' in template
      and "if (isFileForgeDesktop())" in (ROOT / 'src/ui/zip-browser.ts').read_text(encoding='utf-8')
      and "$('zipBrowserCard').hidden = true" in (ROOT / 'src/ui/zip-browser.ts').read_text(encoding='utf-8'),
      'Desktop hides browser quotas and the whole-archive in-memory ZIP reader while Web keeps browser limits')

failed = [message for ok, message in checks if not ok]
for ok, message in checks:
    print(('PASS' if ok else 'FAIL') + '  ' + message)
print(f'DESKTOP UI PROFILE: {len(checks)-len(failed)} PASS / {len(failed)} FAIL')
sys.exit(1 if failed else 0)
