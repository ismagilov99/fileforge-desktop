# Visual fidelity and icon polish checkpoint — 2026-12-23

**Stage:** 5/5, still IN PROGRESS. This document records a visual/packaging improvement, not functional or release acceptance.

## Reference comparison

The original `03_Orbital.webp` reference was opened and compared with the actual `src/ui/template.ts` and `src/style.css`. Before this checkpoint, the application used a centered single-column shell capped at 1,020 px, a horizontal tab strip, and a large introductory hero. That was not the supplied desktop layout. Only parts of its palette were approximated.

The reference depicts a full desktop application: full-width header, left navigation and folder tree, center file/list/thumbnail workspace and dropzone, right archive-parameter inspector, LAN transfer panel, active operation progress, and a bottom status strip. The current product does not yet have all of those functions. In particular, the folder-tree workspace, the reference's full archive capability panel, multi-device LocalSend transfer, and real byte throughput/ETA operation queue are not fully implemented.

## Implemented in this pass

- Replaced the narrow desktop shell with a full-width application workspace and a persistent left navigation rail containing the five real tools already implemented.
- Moved the existing native read-only directory manifest into the Desktop left rail. The manifest displays real directory/file entries with deterministic inline SVG folder/file marks, depth indentation and paginated loading; the top-bar “Открыть папку” action calls the same system picker. The sidebar panel is native-only and remains hidden in the Web profile. Web profile hides both native-only elements, so it does not display a nonfunctional picker.
- Added line icons for the existing tool tabs and a responsive compact tab strip for widths at or below 700 px. The real native read-only directory manifest is now presented as a compact folder browser in the Desktop sidebar, and the header “Открыть папку” action invokes the same system picker (no duplicate/native bypass). Directory rows expose list/listitem semantics; the list itself is not a live region, while the separate status announces loaded counts to avoid reading every item in a 100-row page.
- Made `aria-orientation` and arrow-key navigation follow the actual desktop/compact layout. Desktop tabs use Up/Down; compact tabs use Left/Right; Home/End work in both.
- Refined Orbital spacing, header hierarchy, navigation active state, background depth and cyan/gold accents. Existing Warm Sand and Obsidian token sets remain separate.
- Fixed the initial browser theme-color metadata to match the actual Orbital default.
- Changed the header mark to a 128×128 icon derivative rather than loading the 1024×1024 master for a 36–42 px display.
- Added browser `favicon.ico`, 32×32 PNG favicon and 180×180 Apple touch icon, all derived from the same application icon family as the Tauri assets.
- Preserved the original four WebP references byte-for-byte.
- Added `scripts/verify_visual_assets.py`; integrated it into `npm run verify`, desktop static aliases, Linux and Windows CI, and `scripts/verify_handoff.py`.
- Rewrote README handoff documentation to make it explicit that the complete Markdown source is delivered as a separate artifact and is not duplicated inside the project ZIP.

## Icon verdict

The dedicated logo concept in `04_FileForge_Orbital_Refractive_Catalyst_Logo.webp` is represented by the glass-like refractive F/orbital artwork. The 1024×1024 master at `public/assets/fileforge-icon.png` is byte-identical to `src-tauri/icons/icon.png`. Tauri's multi-resolution ICO and PNG outputs, the browser favicon files and the 128×128 UI mark are verified derivatives/copies from this artwork. The 128×128 UI mark reduces the loaded image payload without changing the visible design at header size.

The small emblem drawn in the top-left corner of `03_Orbital.webp` is not a pixel-identical rendering of the dedicated logo image 04. The project follows the explicit logo candidate in image 04 for the executable/app/browser identity, while taking the overall window design from image 03. This distinction should be kept intentional unless the user selects the image-03 mark as the canonical brand mark.

## Not completed / no false parity claim

This application is closer to the Orbital desktop visual language, but it is **not pixel-identical** to image 03. It still lacks or has incomplete:

- Full expandable folder-tree navigation and folder context/breadcrumb state. The current Desktop folder browser shows the paginated, read-only native manifest with depth indentation; it is not yet a full interactive tree with expand/collapse, per-folder navigation or breadcrumbs.
- The full right-hand archive inspector as pictured, including only capabilities that are actually implemented and security-accepted.
- The reference's media thumbnail workspace and preview lifecycle.
- A real multi-operation queue with byte throughput, ETA, pause/resume and durable recovery.
- LocalSend discovery, trust/pairing and protected transfer UI.
- Exact reference's bottom status strip and cross-volume free-space planning.
- Screenshot comparisons across the reference's 1536×864 layout, minimum desktop window, high-DPI scaling, Warm Sand and Obsidian.
- Native Windows taskbar/titlebar/installer icon inspection on a real Windows build.

These must be implemented as real product capabilities, not decorative controls that imply unsupported behavior. No feature or requirement row is promoted based on CSS/template work alone.

## Verification boundary

`python scripts/verify_visual_assets.py` checks the master and derived icon byte lineage, PNG dimensions, ICO image entry dimensions/offsets/ranges, Tauri icon config, HTML favicon references, optimized template import, unique template IDs, tab/panel ARIA relationships, native-only folder-browser placement/gating, and the header-to-native-picker action wiring. The handoff verifier also runs this check. Theme contrast checks remain separate.

The current authoring environment has no `node_modules/`, pinned Node/npm versions, Playwright package or Windows/WebView2 runtime. Therefore browser visual rendering, Playwright screenshots, full accessibility scan, Vite build, Tauri build, Windows taskbar/installer display and pixel-level parity are NOT RUN. The added E2E cases are authored but not executed here. The original Desktop release/security blockers remain open, and Desktop output stays read-only.
