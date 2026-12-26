#!/usr/bin/env python3
"""Verify FileForge's shared icon lineage and reference-driven UI wiring.

Uses only the Python standard library so it also runs in offline CI lanes.
"""
from __future__ import annotations

import json
import re
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)
    print(f"PASS: {message}")


def png_dimensions(path: Path) -> tuple[int, int]:
    data = path.read_bytes()
    if len(data) < 24 or data[:8] != b"\x89PNG\r\n\x1a\n" or data[12:16] != b"IHDR":
        raise ValueError(f"not a valid PNG header: {path.relative_to(ROOT)}")
    return struct.unpack(">II", data[16:24])


def verify_ico(path: Path) -> set[tuple[int, int]]:
    data = path.read_bytes()
    if len(data) < 6:
        raise ValueError("favicon ICO header is truncated")
    reserved, image_type, count = struct.unpack_from("<HHH", data, 0)
    if reserved != 0 or image_type != 1 or count == 0:
        raise ValueError("favicon is not a valid ICO directory")
    expected_header_end = 6 + 16 * count
    if len(data) < expected_header_end:
        raise ValueError("favicon ICO directory is truncated")
    sizes: set[tuple[int, int]] = set()
    for index in range(count):
        width, height, _colors, _reserved, _planes, _bpp, byte_size, offset = struct.unpack_from(
            "<BBBBHHII", data, 6 + 16 * index
        )
        normalized = (width or 256, height or 256)
        if byte_size == 0 or offset < expected_header_end or offset + byte_size > len(data):
            raise ValueError(f"favicon ICO image entry {index} has an invalid byte range")
        sizes.add(normalized)
    return sizes


def main() -> int:
    try:
        master_public = ROOT / "public/assets/fileforge-icon.png"
        master_tauri = ROOT / "src-tauri/icons/icon.png"
        ui_icon = ROOT / "src/assets/fileforge-icon.png"
        tauri_128 = ROOT / "src-tauri/icons/128x128.png"
        tauri_256 = ROOT / "src-tauri/icons/128x128@2x.png"
        tauri_32 = ROOT / "src-tauri/icons/32x32.png"
        browser_ico = ROOT / "public/favicon.ico"
        tauri_ico = ROOT / "src-tauri/icons/icon.ico"
        browser_32 = ROOT / "public/favicon-32x32.png"
        touch_icon = ROOT / "public/apple-touch-icon.png"

        require(master_public.read_bytes() == master_tauri.read_bytes(),
                "1024px browser master and Tauri master are byte-identical")
        require(png_dimensions(master_public) == (1024, 1024), "master app icon is 1024x1024")
        require(ui_icon.read_bytes() == tauri_128.read_bytes(),
                "UI brand mark is the optimized Tauri 128px derivative")
        require(png_dimensions(ui_icon) == (128, 128), "UI brand mark is 128x128, not an oversized source")
        require(browser_32.read_bytes() == tauri_32.read_bytes(), "browser 32px favicon matches Tauri icon")
        require(browser_ico.read_bytes() == tauri_ico.read_bytes(), "browser ICO matches Tauri multi-resolution icon")
        require(png_dimensions(tauri_256) == (256, 256), "Tauri 2x icon is 256x256")
        require(png_dimensions(touch_icon) == (180, 180), "Apple touch icon is 180x180")
        ico_sizes = verify_ico(browser_ico)
        require({(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)} <= ico_sizes,
                "ICO contains all expected Windows/browser resolutions")

        html = (ROOT / "index.html").read_text(encoding="utf-8")
        template = (ROOT / "src/ui/template.ts").read_text(encoding="utf-8")
        css = (ROOT / "src/style.css").read_text(encoding="utf-8")
        desktop_css = (ROOT / "src/style.desktop.css").read_text(encoding="utf-8")
        main_source = (ROOT / "src/main.ts").read_text(encoding="utf-8")
        config = json.loads((ROOT / "src-tauri/tauri.conf.json").read_text(encoding="utf-8"))
        require('href="./favicon.ico"' in html and 'href="./favicon-32x32.png"' in html
                and 'href="./apple-touch-icon.png"' in html,
                "HTML declares ICO, 32px PNG and Apple touch icon")
        require("import logoUrl from '../assets/fileforge-icon.png'" in template,
                "brand image uses the optimized source asset")
        require('class="workspace"' in template and 'class="sidebar"' in template,
                "template contains the desktop workspace and navigation rail")
        require('id="desktopOpenFolder"' in template and 'id="directoryInspector"' in template,
                "desktop folder action and native folder inspector are present in the shell")
        sidebar_start = template.index('<aside class="sidebar"')
        sidebar_end = template.index('</aside>', sidebar_start)
        require(sidebar_start < template.index('id="directoryInspector"') < sidebar_end,
                "read-only native directory manifest is placed in the left folder rail")
        native_ui = (ROOT / "src/ui/directory-inspector.ts").read_text(encoding="utf-8")
        require("desktopFolderAction.addEventListener('click', () => pick.click())" in native_ui,
                "desktop header folder action invokes the same native picker as the inspector")
        require("document.createElementNS(svgNamespace, 'svg')" in native_ui,
                "folder/file rows use deterministic SVG icons rather than platform glyph fallbacks")
        require('role="list" aria-label="Записи выбранной папки"' in template
                and "row.setAttribute('role', 'listitem')" in native_ui
                and 'id="directoryEntries" aria-live=' not in template,
                "directory manifest uses list semantics and avoids announcing every bulk-added row")
        require('inspector.hidden = true' in native_ui and 'inspector.hidden = false' in native_ui,
                "native folder browser is hidden from Web and shown only in Desktop")
        ids = re.findall(r'\bid="([^"]+)"', template)
        require(len(ids) == len(set(ids)), "template contains no duplicate element IDs")
        for control in re.finditer(r'<button class="tab[^>]*id="([^"]+)"[^>]*aria-controls="([^"]+)"', template):
            tab_id, panel_id = control.groups()
            require(f'id="{panel_id}"' in template and f'aria-labelledby="{tab_id}"' in template,
                    f'tab/panel ARIA relationship is bidirectional: {tab_id} → {panel_id}')
        require('aria-label="Открыть папку"' in template,
                "compact icon-only folder action has an accessible name")
        require('.desktop-app .workspace {' in desktop_css and '.desktop-app .sidebar {' in desktop_css
                and '.desktop-app .directory-inspector {' in desktop_css,
                "Desktop workspace/sidebar/folder browser are styled in a dedicated stylesheet")
        require("await import('./style.desktop.css')" in main_source
                and "document.documentElement.classList.add('desktop-app')" in main_source,
                "Tauri loads Desktop CSS after setting its runtime profile; Web does not load it")
        configured_icons = config["bundle"]["icon"]
        for relative in configured_icons:
            require((ROOT / "src-tauri" / relative).is_file(), f"Tauri bundle icon exists: {relative}")
        print(f"VISUAL ASSETS: PASS — ICO resolutions: {', '.join(f'{w}x{h}' for w, h in sorted(ico_sizes))}")
        return 0
    except (OSError, ValueError, KeyError, TypeError, json.JSONDecodeError) as error:
        print(f"VISUAL ASSETS: FAIL — {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
