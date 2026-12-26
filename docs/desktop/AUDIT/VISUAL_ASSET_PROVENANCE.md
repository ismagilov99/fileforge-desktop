# FileForge visual asset provenance and fidelity

The four reference images below are copied byte-for-byte from the original user-provided handoff archive. No external images, generated substitutes or recompressed variants are used as theme references.

| Original file | Integrated path | SHA-256 |
|---|---|---|
| `01_Warm_Sand.webp` | `public/visual-references/01_Warm_Sand.webp` | `ccfc3ed7b4c69af06cb1f0f1db8a921c6b2a8faf65730a9dd3e62f8c5b0fa0df` |
| `02_Obsidian.webp` | `public/visual-references/02_Obsidian.webp` | `8d99c2dd096d1d95e0f17ccf56c0b4c0880c1ff466b8a0b670c01ab5a3b7e9cc` |
| `03_Orbital.webp` | `public/visual-references/03_Orbital.webp` | `0f603fd8de04a5f6e94b6d3faee621fb9fc158436a7a16dc404ae2601450bac9` |
| `04_FileForge_Orbital_Refractive_Catalyst_Logo.webp` | `public/visual-references/04_FileForge_Orbital_Refractive_Catalyst_Logo.webp` | `59f2b8315f169e85a70c1e89e89e9cce9910d5c2c15182f8780f69e5c44224fa` |

## Icon lineage

The canonical 1024×1024 master is `src-tauri/icons/icon.png`; `public/assets/fileforge-icon.png` is byte-identical. The Tauri `128x128.png`, `128x128@2x.png`, `32x32.png` and multi-resolution `icon.ico` are the application-package variants. The UI now imports the 128×128 Tauri derivative as `src/assets/fileforge-icon.png`, avoiding a 755 KB image for a 36–42 px header mark. Browser icons are derived from the same package set: `public/favicon.ico` is byte-identical to Tauri `icon.ico`, `public/favicon-32x32.png` is byte-identical to Tauri `32x32.png`, and `public/apple-touch-icon.png` is a 180×180 derivative of the master icon. The reference image 04 is the visual concept/provenance record; the application executable uses the icon artwork, not the full poster with title/caption.

`npm run test:visual-assets` verifies these relationships using only the Python standard library. It checks PNG dimensions, ICO directory entries and data ranges, HTML favicon declarations, Tauri icon configuration and workspace/sidebar markers. The handoff verifier runs this audit automatically.

## Theme and workspace fidelity

The three selectable theme implementations are named `orbital`, `warm-sand` and `obsidian`. Their color variables are adapted from the corresponding original screenshots. The Orbital desktop screenshot is a full window concept: top application bar, left navigation rail, central working area, right archive inspector, folder tree, previews, task progress and LAN-transfer surface.

The current UI was previously only a narrow single-column form with horizontal tabs. The latest visual pass moves the real five tool tabs into a responsive left navigation rail on desktop and a horizontally scrollable tab strip on compact screens; adds a full-width application header; aligns the ARIA tab orientation and keyboard controls with the responsive layout; and brings the Orbital palette closer to the dark-navy/cyan/gold treatment. The existing native read-only directory manifest is presented in the Desktop left rail with depth indentation/pagination, and the header “Открыть папку” action invokes the same existing picker. Those native-only controls are hidden in the Web profile. Warm Sand and Obsidian retain separate variable sets.

**The application is not pixel-identical to reference 03.** A full expandable folder tree with folder navigation/breadcrumbs, the right-hand advanced archive inspector as shown, image-preview workbench, transfer queue with real speed/ETA and LocalSend, and several archive-format/encryption controls are not all implemented. The current native folder manifest is read-only and depth-indented; it is not a full tree explorer. They must not be added as decorative or fake controls. Exact screenshot parity requires those real product capabilities, responsive design, and screenshot comparison at the same target resolution. Visual-source preservation and token contrast checks do not prove pixel parity.

## Acceptance

Theme token contrast checks are source-level checks. `npm run test:visual-assets` validates image lineage and structural wiring. Playwright screenshot comparison, actual browser rendering, Tauri Windows titlebar/taskbar/installer icon inspection, high-DPI checks, and accessibility verification still require the pinned dependencies and target runtime. No visual or application release acceptance is claimed solely from static checks.


## 2026-12-23 — User-supplied icon reference derivative

The binary source bundle supplied as Markdown did not contain the original icon bytes; it listed binary assets by size and SHA-256 only. A separate user-uploaded reference archive did include `1000116285.png`, a 2048×2048 logo concept poster. For this UI patch, the central square artwork was cropped from `(300, 300)` to `(1748, 1748)` and resized with Lanczos to produce a 1024×1024 candidate master. Tauri and browser icon derivatives were generated from that master. This is a visually grounded reconstruction from the supplied source image, **not a byte-identical recovery of the original packaged icon**; compare it with the original project binary before final release acceptance.
