# FileForge visual asset provenance

The four reference images below are copied byte-for-byte from the original user-provided handoff archive. No external images, generated substitutes or recompressed variants are used as theme references.

| Original file | Integrated path | SHA-256 |
|---|---|---|
| `01_Warm_Sand.webp` | `public/visual-references/01_Warm_Sand.webp` | `ccfc3ed7b4c69af06cb1f0f1db8a921c6b2a8faf65730a9dd3e62f8c5b0fa0df` |
| `02_Obsidian.webp` | `public/visual-references/02_Obsidian.webp` | `8d99c2dd096d1d95e0f17ccf56c0b4c0880c1ff466b8a0b670c01ab5a3b7e9cc` |
| `03_Orbital.webp` | `public/visual-references/03_Orbital.webp` | `0f603fd8de04a5f6e94b6d3faee621fb9fc158436a7a16dc404ae2601450bac9` |
| `04_FileForge_Orbital_Refractive_Catalyst_Logo.webp` | `public/visual-references/04_FileForge_Orbital_Refractive_Catalyst_Logo.webp` | `59f2b8315f169e85a70c1e89e89e9cce9910d5c2c15182f8780f69e5c44224fa` |

The selected application logo is the supplied candidate `src-tauri/icons/icon.png`, copied into `src/assets/fileforge-icon.png` for bundler-managed UI use. The Tauri application has five platform icon outputs: `32x32.png`, `128x128.png`, `128x128@2x.png`, `icon.ico`, and `icon.png`.

The three theme implementations are named `orbital`, `warm-sand` and `obsidian`. Their color variables are adapted from the corresponding original screenshots. These references remain available in the package for exact visual comparison. Theme wiring is present in source; screenshot-based visual QA, contrast audit and browser/WebView E2E are still required before release.
