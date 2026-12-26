# FileForge 5.5.2 — полный исходный код проекта

Этот документ содержит полный снимок всех файлов проекта, включая скрытые конфигурационные файлы, тесты, документацию, workflows и `MANIFEST.sha256`. Содержимое каждого файла приведено полностью.

Всего файлов: **81**. Источник: каталог `FileForge_5_5`.

## Содержание

- `.editorconfig`
- `.github/dependabot.yml`
- `.github/workflows/ci.yml`
- `.github/workflows/deploy.yml`
- `.github/workflows/prepare-lockfile.yml`
- `.gitignore`
- `.npmrc`
- `.nvmrc`
- `CHANGELOG.md`
- `CONTRIBUTING.md`
- `MANIFEST.sha256`
- `README.md`
- `SECURITY.md`
- `biome.json`
- `docs/ACCESSIBILITY.md`
- `docs/ARCHITECTURE.md`
- `docs/BROWSER_SUPPORT.md`
- `docs/FIFTH_AUDIT_REPORT.md`
- `docs/FOURTH_AUDIT_REPORT.md`
- `docs/IMPLEMENTATION_STATUS.md`
- `docs/LIMITS.md`
- `docs/LIMIT_RESTORATION_REPORT.md`
- `docs/PERFORMANCE.md`
- `docs/SECOND_AUDIT_REPORT.md`
- `docs/SIXTH_AUDIT_REPORT.md`
- `docs/THIRD_AUDIT_REPORT.md`
- `docs/THREAT_MODEL.md`
- `e2e/accessibility.spec.ts`
- `e2e/fileforge.spec.ts`
- `index.html`
- `package.json`
- `playwright.config.ts`
- `scripts/check-production-csp.mjs`
- `scripts/generate-manifest.mjs`
- `scripts/generate-sbom.mjs`
- `src/core/config.ts`
- `src/core/crc32.ts`
- `src/core/download.ts`
- `src/core/errors.ts`
- `src/core/file-names.ts`
- `src/core/history.ts`
- `src/core/ids.ts`
- `src/core/operation-state.ts`
- `src/core/validation.ts`
- `src/core/worker-client.ts`
- `src/core/zip-security.ts`
- `src/engines/archive.ts`
- `src/engines/background.ts`
- `src/engines/images.ts`
- `src/engines/merge.ts`
- `src/engines/text.ts`
- `src/main.ts`
- `src/style.css`
- `src/ui/archive-tab.ts`
- `src/ui/dom.ts`
- `src/ui/history-panel.ts`
- `src/ui/images-tab.ts`
- `src/ui/merge-tab.ts`
- `src/ui/operation.ts`
- `src/ui/state.ts`
- `src/ui/tabs.ts`
- `src/ui/template.ts`
- `src/ui/text-tab.ts`
- `src/ui/theme.ts`
- `src/workers/archive.worker.ts`
- `src/workers/export.worker.ts`
- `src/workers/image.worker.ts`
- `src/workers/merge-import.worker.ts`
- `tests/archive.test.ts`
- `tests/config.test.ts`
- `tests/csp.test.ts`
- `tests/file-names.test.ts`
- `tests/history.test.ts`
- `tests/images.test.ts`
- `tests/merge.test.ts`
- `tests/operation-state.test.ts`
- `tests/text.test.ts`
- `tests/validation.test.ts`
- `tests/zip-security.test.ts`
- `tsconfig.json`
- `vite.config.ts`

---

## `.editorconfig`

````
root = true

[*]
charset = utf-8
end_of_line = lf
insert_final_newline = true
indent_style = space
indent_size = 2
trim_trailing_whitespace = true

[*.md]
trim_trailing_whitespace = false
````

## `.github/dependabot.yml`

````
version: 2
updates:
  - package-ecosystem: npm
    directory: "/"
    schedule:
      interval: weekly
    open-pull-requests-limit: 5
    groups:
      production-dependencies:
        dependency-type: production
      development-tooling:
        dependency-type: development
  - package-ecosystem: github-actions
    directory: "/"
    schedule:
      interval: weekly
    open-pull-requests-limit: 5
````

## `.github/workflows/ci.yml`

````
name: CI

on:
  push:
    branches: [main]
  pull_request:
    branches: [main]

permissions:
  contents: read
  actions: read

concurrency:
  group: ci-${{ github.ref }}
  cancel-in-progress: true

jobs:
  validate:
    runs-on: ubuntu-latest
    timeout-minutes: 45
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - name: Require a reproducible dependency lock
        run: |
          if [ ! -f package-lock.json ]; then
            echo "package-lock.json is missing. Run the Prepare dependency lock workflow, download its verified artifact, and commit package-lock.json plus MANIFEST.sha256."
            exit 1
          fi
      - uses: actions/setup-node@949feb2413d6458794dcd2491c4babbbce0c15c1 # v7.1.0
        with:
          node-version: 24.22.3
          cache: npm
      - name: Install and verify the pinned npm release
        run: |
          npm install --global npm@11.19.1
          test "$(node --version)" = "v24.22.3"
          test "$(npm --version)" = "11.19.1"
      - run: npm ci --no-audit --no-fund
      - run: npm run manifest:check
      - run: npm run format:check
      - run: npm run lint
      - run: npm run typecheck
      - run: npm test
      - run: npm run build
      - run: npm run audit
      - run: npx playwright install --with-deps chromium firefox webkit
      - run: npm run test:e2e
      - name: Generate CycloneDX SBOM
        run: npm run sbom -- "$RUNNER_TEMP/fileforge-sbom.cdx.json"
      - name: Upload software bill of materials
        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: fileforge-sbom
          path: ${{ runner.temp }}/fileforge-sbom.cdx.json
          if-no-files-found: error
          retention-days: 30
````

## `.github/workflows/deploy.yml`

````
name: Deploy FileForge to GitHub Pages

on:
  push:
    branches: [main]
  workflow_dispatch:

permissions:
  contents: read
  actions: read
  pages: write
  id-token: write

concurrency:
  group: github-pages
  cancel-in-progress: true

jobs:
  build:
    runs-on: ubuntu-latest
    timeout-minutes: 45
    environment:
      name: github-pages
      url: ${{ steps.deployment.outputs.page_url }}
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - name: Require a reproducible dependency lock
        run: |
          if [ ! -f package-lock.json ]; then
            echo "package-lock.json is missing. Release is blocked until the lockfile and refreshed manifest are committed."
            exit 1
          fi
      - uses: actions/setup-node@949feb2413d6458794dcd2491c4babbbce0c15c1 # v7.1.0
        with:
          node-version: 24.22.3
          cache: npm
      - name: Install and verify the pinned npm release
        run: |
          npm install --global npm@11.19.1
          test "$(node --version)" = "v24.22.3"
          test "$(npm --version)" = "11.19.1"
      - uses: actions/configure-pages@45bfe0192ca1faeb007ade9deae92b16b8254a0d # v6.0.0
      - run: npm ci --no-audit --no-fund
      - run: npm run manifest:check
      - run: npm run format:check
      - run: npm run lint
      - run: npm run typecheck
      - run: npm test
      - run: npm run build
      - run: npx playwright install --with-deps chromium firefox webkit
      - run: npm run test:e2e
      - run: npm run audit
      - name: Generate CycloneDX SBOM
        run: npm run sbom -- "$RUNNER_TEMP/fileforge-sbom.cdx.json"
      - name: Upload software bill of materials
        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: fileforge-sbom-release
          path: ${{ runner.temp }}/fileforge-sbom.cdx.json
          if-no-files-found: error
          retention-days: 30
      - uses: actions/upload-pages-artifact@fc324d3547104276b827a68afc52ff2a11cc49c9 # v5.0.0
        with:
          path: ./dist
      - id: deployment
        uses: actions/deploy-pages@368f82528645a54fb793d4d04e342629a3f51346 # v5.0.1
````

## `.github/workflows/prepare-lockfile.yml`

````
name: Prepare dependency lock

on:
  workflow_dispatch:

permissions:
  contents: read
  actions: read

concurrency:
  group: prepare-lockfile-${{ github.ref }}
  cancel-in-progress: false

jobs:
  prepare:
    runs-on: ubuntu-latest
    timeout-minutes: 60
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - uses: actions/setup-node@949feb2413d6458794dcd2491c4babbbce0c15c1 # v7.1.0
        with:
          node-version: 24.22.3
      - name: Install and verify the pinned npm release
        run: |
          npm install --global npm@11.19.1
          test "$(node --version)" = "v24.22.3"
          test "$(npm --version)" = "11.19.1"
      - name: Generate the lockfile from exact direct dependency versions
        run: npm install --package-lock-only --ignore-scripts --no-audit --no-fund
      - name: Reinstall strictly from the generated lockfile
        run: npm ci --no-audit --no-fund
      - run: npm run format:check
      - run: npm run lint
      - run: npm run typecheck
      - run: npm test
      - run: npm run build
      - run: npx playwright install --with-deps chromium firefox webkit
      - run: npm run test:e2e
      - run: npm run audit
      - name: Regenerate and verify the source manifest
        run: npm run manifest:write && npm run manifest:check
      - name: Generate CycloneDX SBOM
        run: npm run sbom -- "$RUNNER_TEMP/fileforge-sbom.cdx.json"
      - name: Stage release prerequisites
        run: |
          mkdir -p "$RUNNER_TEMP/fileforge-release-prerequisites"
          cp package-lock.json MANIFEST.sha256 "$RUNNER_TEMP/fileforge-release-prerequisites/"
          cp "$RUNNER_TEMP/fileforge-sbom.cdx.json" "$RUNNER_TEMP/fileforge-release-prerequisites/"
          printf '%s\n' "Generated by the Prepare dependency lock workflow after npm ci, code checks, browser tests, build and npm audit." > "$RUNNER_TEMP/fileforge-release-prerequisites/README.txt"
      - name: Upload lockfile and validation evidence
        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: fileforge-release-prerequisites
          path: ${{ runner.temp }}/fileforge-release-prerequisites/
          if-no-files-found: error
          retention-days: 14
````

## `.gitignore`

````
node_modules/
dist/
coverage/
.DS_Store
*.log
.npm/
playwright-report/
test-results/
fileforge-sbom.cdx.json
````

## `.npmrc`

````
engine-strict=true
save-exact=true
````

## `.nvmrc`

````
24.22.3
````

## `CHANGELOG.md`

````
# Changelog

## 5.5.2 — ZIP import folder-limit consistency and input-validation hardening

- Fixed the ZIP import folder-count bug: the parser now uses `LIMITS.merge.maxFolders` (150) for both the comparison and the user-facing error text instead of a stale hardcoded 100.
- Kept ZIP creation and ZIP import folder limits tied to one `MAX_ZIP_FOLDERS` constant; added configuration and boundary regression tests for exactly 150 accepted and 151 rejected explicit directory entries.
- Rejected malformed ZIP directory records with non-zero compressed/uncompressed sizes, non-zero CRC32 or a non-STORE method. The direct bounded extractor repeats this integrity check for directory metadata it receives outside the normal parser path.
- Corrected merge preflight counting: unsupported non-text files inside a ZIP are skipped and no longer consume the 100-file merged-text allowance. Supported text entries remain subject to the same hard limit before extraction.
- Centralized basename-based extension detection. Dots in parent folders no longer corrupt extension detection for ZIP entries; extensionless `Dockerfile`/`Makefile` and dotfiles such as `.gitignore` are recognized consistently by validation, merge and archive sorting.
- Hardened the text export Worker boundary against invalid runtime payload types and unsupported format values; merge export validates content/metadata sizes rather than trusting structured-clone input types.
- Added regression coverage for the reported ZIP folder-limit mismatch, the exact folder boundary, malformed directory CRC, invalid Worker payloads, dotted parent paths, extensionless text files and mixed text/non-text ZIP imports.
- Updated the active threat model and implementation status. Runtime checks listed in the delivery report were executed independently under Node; the pinned npm toolchain, Vitest, Biome, Vite build, Playwright and device checks remain unverified in this authoring environment.

## 5.5.1 — restore original capacity values and remove remaining undersized caps

- Restored original input limits: 150 images/archive files, 50 MiB per file, 400 MiB aggregate image/archive input, 10 MiB text input, 100 MiB ZIP input, 100 merge files, 50 MiB per merge text file/entry and 30 MiB merged output; retained the original 8,192 px canvas and 92% default quality.
- Raised image preflight to 67,108,864 pixels and 65,535 px input side so a full 8,192 × 8,192 output canvas is no longer blocked. Restored SVG input to the original 50 MiB per-image allowance (the interim 5 MiB internal cap is removed).
- Increased archive folder capacity to 150 and synchronized archive UI, ZIP parser and tests.
- Retained bounded output sizes, CRC32 validation, decompression-ratio guard, path validation, fail-closed checks, workers and cancellation.
- Added regression tests for the restored configuration profile and changed the UI hints to read directly from the central configuration.
- Documented the restored profile and the distinction between server load and client-side memory in `docs/LIMITS.md`.

## 5.4.2 — production E2E and pinned toolchain

- Changed Playwright's web server from the Vite development server to `vite preview`, so browser tests exercise the production bundle and production CSP.
- Reordered lockfile preparation and deployment workflows so production build completes before browser E2E tests.
- Explicitly install and verify npm 11.19.1 in all GitHub workflows; Node 24.22.3 and npm 11.19.1 are now checked, not merely assumed from `setup-node`.
- Moved the missing-lock check before npm cache setup in CI and deployment, producing a clear intentional failure instead of a cache-key error.
- Removed a non-enforceable `Permissions-Policy` meta tag; documented that the policy requires a response header and added a regression test to prevent a false security signal.
- Added a runtime iframe guard and a Playwright case because meta CSP cannot set `frame-ancestors` on GitHub Pages.
- Added a fifth audit follow-up and updated implementation evidence to reflect 29 independent runtime checks and the 95 unit/integration plus 16 browser test cases prepared.


## 5.4.1 — production CSP and reproducible source integrity

- Removed the local-development WebSocket exception from the production Content Security Policy; Vite adds the loopback-only HMR permission in serve mode only.
- Removed unnecessary `data:` image/font and blob Worker sources; retained Blob images for local previews/downloads and same-origin module Workers.
- Restricted HTML forms with `form-action 'none'`; FileForge does not submit user files or data to a form endpoint.
- Added a post-build CSP verifier so production builds fail if the generated HTML broadens network, script or worker sources.
- Tightened dependency audit severity gate from high to low; any published advisory severity blocks the release pending review.
- Made source-manifest ordering bytewise deterministic instead of locale-sensitive.
- Added source-level regression tests for the production CSP and dev-only HMR exception.
- Tightened BMP pixel offset/DIB version checks, WebP chunk-length checks and JPEG SOF component-table validation before native decoding.

## 5.4.0 — third audit, conservative resource budgets and runtime hardening

- Reduced default resource budgets for image conversion, archive creation, text export and ZIP/text merge to lower peak-memory risk on mobile devices. These are application limits, not a guarantee against browser/OS out-of-memory termination.
- Added a bounded history-storage parser and runtime validation for callers and stored metadata; malformed or oversized localStorage content is ignored without blocking file operations.
- Replaced per-keystroke Blob allocation and `Array.from()` character allocation with a single-pass UTF-8/code-point counter; malformed UTF-16 is reported and export is blocked rather than silently rewritten.
- Added per-batch compressed input limits before reading merge files, capped skipped-entry detail memory while retaining an exact skip count, and removed an unnecessary Blob allocation when measuring decoded UTF-8 source bytes.
- Tightened image header preflight for PNG IHDR CRC, GIF signature, BMP header size and WebP RIFF declared length; retained a second pixel/dimension check after native decode in the Worker.
- Release image bitmap and OffscreenCanvas backing storage promptly after each conversion.
- Validate download basenames at the final download boundary; invalid path-like/control names cannot be passed to the browser download attribute.
- Added `.npmrc` `engine-strict=true` and removed npm-cache lookup from the lockfile-bootstrap workflow so it can run before a lockfile exists.
- Corrected documentation to match the actual 5.4 resource limits and the Node/npm runtime pinned by CI.
- Added regression tests for history tampering, impossible File-like sizes and large ZIP batches with capped skip details.
- Added an explicit `Prepare dependency lock` GitHub Actions workflow. It generates a real lockfile with npm on a compatible runner, runs release checks and uploads lockfile, manifest and SBOM for review; no lockfile is fabricated in the authoring environment.
- Added a third-audit report and updated implementation status. Actual pinned npm install, Vitest, Biome, Vite build, Playwright, npm audit, SBOM and physical-device tests remain release gates until they are executed in the runner/device environment.


## 5.3.0 — second deep-audit hardening

- Corrected the SBOM script to use npm 10's stdout output instead of the unsupported `--output-file` option.
- Changed Vite dev/preview defaults to loopback (`127.0.0.1`) so the development server is not exposed to the local network by default.
- Reviewed the current Vite GHSA-p4f5-76q4-ffq7 advisory: pinned Vite 8.3.8 is above the patched 8.3.7 version; network exposure is still avoided by default.
- Extended independent runtime checks for the text/merge engine and synchronized filename previews with the selected output format.
- Added explicit PNG IHDR chunk validation and a hard count for explicit ZIP directory entries.
- Added accessible progressbar semantics for indeterminate operations.
- Enforced the 100-unique-folder limit across both explicitly created folders and folders assigned to files; added a regression test for the combined limit.

- Centralized operation exclusion now includes image and merge preparation, not only final processing; overlapping heavy workflows are rejected consistently.
- Added cancellation for image-batch preparation and SHA-256 duplicate checks. Cancelling is atomic: the incoming batch is not partially committed and previously selected images remain intact.
- Corrected the CSV formula-injection warning. CSV bytes remain faithful to the source; the interface explicitly warns that spreadsheet applications may interpret leading `=`, `+`, `-` or `@` as formulas.
- Hardened drag-and-drop `dragleave` handling for non-Node `relatedTarget` values.
- Avoided an unnecessary copy of compressed ZIP entry bytes before streaming decompression.
- Added a documented non-cryptographic identifier fallback for environments without `crypto.randomUUID()`; these identifiers are not security tokens.
- Expanded tests for operation-state exclusion, cancellation, CSV formula-like values, fallback IDs and 320 px mobile layout.
- Strengthened the deploy workflow so production publication also requires browser E2E tests.
- Added a second-audit report listing verified fixes and remaining release blockers.

## 5.2.0 — deep-audit hardening

- Split all major UI responsibilities into focused modules; kept `main.ts` as a composition root.
- Added dedicated Workers for image conversion, text export/merge output, ZIP creation and ZIP/text input preparation.
- Added worker timeout, cancellation and cleanup handling for image conversion.
- Fixed archive file/directory path conflicts so an output ZIP cannot contain an entry that is both a file and a parent directory.
- Added regression tests for archive path collisions and additional real-browser image conversion flow.
- Made output-name preview deterministic: the filename shown before download is the filename actually used; a new automatic suggestion is prepared for the next run.
- Added a browser E2E case for automatic output naming and narrow-viewport overflow.
- Updated release, architecture, threat-model, browser, accessibility and performance documentation.
- Tightened CI release gate: no lockfile means CI/deploy intentionally stop.

## 5.1.0 — engineering hardening

- Added UI module separation and centralized operation state.
- Moved ZIP/text export, archive creation and merge-input preparation into dedicated Web Workers.
- Removed fabricated progress percentages from text export.
- Added ZIP DEFLATE, data-descriptor, archive-creation and history test coverage.
- Added SHA-256 duplicate detection for small images and stricter image signature/extension validation.
- Added visible manual download fallbacks, Playwright/axe configuration, Biome and SHA-256 manifest tooling.

## 5.0.0 — modular TypeScript rebuild

- First rebuild of the original single-file application using TypeScript and Vite.
- Preserved local-first file processing and four initial workflows.
````

## `CONTRIBUTING.md`

````
# Contributing

## Before changing code

1. Read `docs/ARCHITECTURE.md` and `docs/THREAT_MODEL.md`.
2. Keep user data unchanged unless the selected output format necessarily requires encoding/escaping.
3. Keep browser APIs behind small boundaries where practical.
4. Never add silent fallbacks that can return a result with a different format or weaker security properties.
5. Update tests and documentation in the same change.

## Local setup

```bash
npm install
npm run dev
```

Commit the generated `package-lock.json`; CI uses `npm ci` and intentionally fails without a lock file.

## Validation before a pull request

```bash
npm run manifest:write
npm run format
npm run check
npm run build
npx playwright install chromium firefox webkit
npm run test:e2e
npm run audit
npm run manifest:write
npm run manifest:check
```

Review the manifest diff and the dependency lockfile. Do not commit `node_modules`, `dist`, Playwright output, test videos, local files or user documents.

## Architecture rules

- `core/`: deterministic policies, types, validation, error contracts and browser-independent helpers.
- `engines/`: use-case logic and format processing; no UI access.
- `workers/`: background execution and message protocol adapters.
- `ui/`: DOM, state presentation and user interaction; no file-format parsing beyond presentation.
- `tests/`: deterministic unit/integration fixtures.
- `e2e/`: browser-visible workflows, real download behavior and automated accessibility checks.

Use focused modules. `main.ts` must remain a small composition root.
````

## `MANIFEST.sha256`

````
a6b98ea7cb6d61ed8d430dd0dffa46c87012b5cf859d4ce7207898954951fdcd  .editorconfig
8379b6ee979188839547f33d11f97f6b9cec2670ffea481bbae19dcf04f08f84  .github/dependabot.yml
d85e03de2d3de246cc5d6e173767a8f1e7c761eb995f952eb784622f6da2ccf5  .github/workflows/ci.yml
3e91d38e433bf7baa45bcedea676914b2216ee32f92c21b41813bfbe6b79b36a  .github/workflows/deploy.yml
ed8c15e0006d7f3a8cff96eb53bc412893a3a72fc0d4cf717d04d2afcbd85a89  .github/workflows/prepare-lockfile.yml
ee5af85e1463872a538d2cccae7d68bfe0140fbf697fdc64ad8b11775ec539da  .gitignore
3b88d1057add6f92ec23dc22dd017e312ded13a042deb0ba6f08bad85d936456  .npmrc
584f19ccde29925286e32f566a2aa06c89efb4e2eb2bb2fc9ea5d56e2d190ac4  .nvmrc
fdf552c30f089c13f3bb363a27e5b9132a59404b25f3700ab330fc443e0abfee  CHANGELOG.md
f83132ca960f57811139278bbbb068d3937152cd66782c624439cfc9be064604  CONTRIBUTING.md
78501e487e6f715df4ba0f736c70b06e75922b722b0d85050e6c617c23265daf  README.md
b9ac4947fb75e7f39ca5b71fb1dfdf58a87e8da6fc00ca9c18a0c46829897f2a  SECURITY.md
8b95e7aecee60192e8fa1e47256d84f8090f881c2a650ecfa96b022d8b490fde  biome.json
e87ed834d590fcf40f7373c76ba4b69f1d7d317a10457138a139b6fca4bb531d  docs/ACCESSIBILITY.md
ccc361d81c49ad1af79334dc871bafebc99d9e5abf27dd30672a26045c91ba1b  docs/ARCHITECTURE.md
678dc8c4d19395d266191913e877d8d6cee04eb047fa644065bcaf16c7f609ca  docs/BROWSER_SUPPORT.md
d811b1a3916b9eb0f6838981b06b176b72327589fe9193776b94a0ed4c801864  docs/FIFTH_AUDIT_REPORT.md
56499372c42ed7148ec6cda3f713f6a1c4147d3c56e99bc60ae40eb972b2f40d  docs/FOURTH_AUDIT_REPORT.md
17dfbc77bf43e7b89aa1cc2ba0a05e4a24f8cf92876e6e534a0b87f61c5e61a4  docs/IMPLEMENTATION_STATUS.md
a7afc9267acc87db97163c7f1ddb77a010677b4a256d83b908b3bbb7e4fa96cf  docs/LIMITS.md
be7a9751e4d65eea65e661a41975c8e97389ce623a59b4ed8f6986dd29321f35  docs/LIMIT_RESTORATION_REPORT.md
f9b23269732ef9f3fdb0b4518ea897b62f835638eba5b3cbaed20e35e4e8e3d3  docs/PERFORMANCE.md
3669a0b552ee524dc53ed52fd17617ac3dbd2fbb81edd765deae94cd0e7820ec  docs/SECOND_AUDIT_REPORT.md
ed624bc8d5a0b9c733979a5712d77109b06efbe6eb63958a370117b3e54ff682  docs/SIXTH_AUDIT_REPORT.md
a4252121438606b8719d715a09d1e288ef98e0ee123e57f1c729ecdb0cfd0b1b  docs/THIRD_AUDIT_REPORT.md
4f722d2b4b87e74f6a6057c12a22ea76a304ed1b159b507f451a1eb69eb29ab4  docs/THREAT_MODEL.md
b86752701ee3c620fa3a4c859ee9ba43d9d2a98a918b7922745a43eddf1d2888  e2e/accessibility.spec.ts
2031ac3cf58221988160e7530d89da54fbd97507678e69c8fc721d4c1c1434e9  e2e/fileforge.spec.ts
f613689fc3013324f3cc1c73d7fceb98c2d1005a7cbc061dcd4fcea0ba3c2fc6  index.html
fd0e73b37670bb63f9054ce841eda596ee1e0e6e4e77237450581e69d5fca53d  package.json
e1687c415fdfa8178fb7de91c3847a416d2e49edf6c238cc94ae7a04e9979684  playwright.config.ts
457ecc521acce3c8c5e9a73b3871bff40377c9e1a451d3b749737cc5e2f4caec  scripts/check-production-csp.mjs
acc0c76af9ec51b894388e826884870c1afd03558884649cf2ef428dade8fd44  scripts/generate-manifest.mjs
57743c0e9594df2c25b9a3466c2a1453234753c7b23c2dfcf976e0ef01f36bd5  scripts/generate-sbom.mjs
06c592efd44945bcee80018a6d022718a2ee7aebb3f60229b90e40e9b532b4c2  src/core/config.ts
422c6bcbd27695a3a62efa5127a92ea9321e001fda2cd3cda291976a62dc6318  src/core/crc32.ts
7aedc72c34bb860afb624489d04708b839dc06929fe4f696b00b271241e648c4  src/core/download.ts
da8e53e9cac945bb316f3b88c00f272dea247bb035d3f35ccdc6d85b2c823ed6  src/core/errors.ts
e2db73c94246ad2fd5a0c41743b7e6e6e4a7c04dd0c249a8eaa7d4f1304a313a  src/core/file-names.ts
d1683deae1af8316944dafbdaeda1ef4ba8e962a058b71d0cc66be6fe98991f5  src/core/history.ts
76639e65303a6f791a7607500c1e923054bcfa0897bde6a1994f02cfc8cd700b  src/core/ids.ts
d03d5298e06d48a87fbcf225e4213014e42b24d44a258f79fb779c3228bb7f30  src/core/operation-state.ts
7219f2bc46c1259a85b0ed51cb3d54d4e226355886624affa0a52a77a54c7719  src/core/validation.ts
206c2daefca14bd07d22662bb55d31d64f7f2fba6708aead07f859bf9ac6fa74  src/core/worker-client.ts
95e006e724d0fe89092c54fa00081344e6c2f754bc6e6a1c4af9681b290a81d7  src/core/zip-security.ts
d1f63bc9ae996a9ae9e9b9fd1af4563030988e6333052afbd39d68db9e1cc83a  src/engines/archive.ts
0fc512db577d8ebda47d2fdb0a073b70ef6eb32af3b6461ea5627a53129327ff  src/engines/background.ts
8c5ea8f319d1114a197623e97fbc849998854d207bf7fd64d80eeea25e7052dc  src/engines/images.ts
69bed45c7afb816db7d1c8e1e39b122a2135b24eb733c174e0ccf4934ff90ecb  src/engines/merge.ts
0d259fdf855d986923ff678b21336d5368096a0e3401473cd9695340c6d22448  src/engines/text.ts
149a8990e4a97427d1f24d645615be2f6151d0d7fb69596ffcff57df31883a37  src/main.ts
eacbb87dd3b5a307568a10876f023930585930667c9edcb9f850c0c8c7d837d7  src/style.css
1c44130f136231ee0e5753586e1651a46a5f9732647c362270607ec22d5d40a4  src/ui/archive-tab.ts
04c20fab67705c7e219e8ad0997f98edbf80c907cde29a7e6e90e7961d470d06  src/ui/dom.ts
3cc13fe3b9bf124e4c05b8f07701f19232ed109ff2fdb9909043a1d7bcc3336a  src/ui/history-panel.ts
c296b6fb4310bea9edad5424d1d6136ed5e8a5abf7a1c8c6d736d1f78eff195f  src/ui/images-tab.ts
1229740f02292b1241a215f9e6c726f4247fba796c185acbf5ab6e9bcf5ba9a5  src/ui/merge-tab.ts
9f5e2ed549d04dddfb84d0dbd7a59e945338864c08a9279dc14679103292cf64  src/ui/operation.ts
45619d4680f0dceeee1e119ac12b1562d91c6fe536ebe4402e16c0fa6485719a  src/ui/state.ts
8ee382e99b0e6f8a7fed2c57bd828b6cf80ad2b76f6da3b4a53e7176f44615fe  src/ui/tabs.ts
e3bed13692e448bfa09c3d5cc8fcb73393c1f3cbfccb8261728f8ed6a80f0b6a  src/ui/template.ts
df7f4591930af44c3c6453bc8661fddaa33c15c9232b53bde9923cf6f56fbbac  src/ui/text-tab.ts
569b13fd66c6100d90e96f1ee7f88b62622833a4153918ca3a2055b010c78380  src/ui/theme.ts
badce5f9bf74805e77c409a70145c5a6e3c7246e7f4f24d3bf1c7d6a399f068a  src/workers/archive.worker.ts
b1dbd3d3331e0ba0e653f413ee03c8e3d720c4637554ad0920b53376733e51a1  src/workers/export.worker.ts
982724075a19f07f58f705510570472da9c89e5b1a8ced63eec6a28db0a7881c  src/workers/image.worker.ts
2a06884502d268e6cd50ce4782ff9727353edb1506fbfaae1a226928596b2d99  src/workers/merge-import.worker.ts
4912fd50da8423dc8b5004ef242f297db81bfa1384906830f79a1126557986db  tests/archive.test.ts
5b8eb389d6078c2c94b4b55a65a3e40803dd281713ce5e5b788b5d7bbc9ce7ee  tests/config.test.ts
b31a07af208e84ecf28bd5cd3ff417ec2aedf7d84082a41ca238f2dd7e6c7630  tests/csp.test.ts
b7f895cb393b1180211e68a9ea005f83a4abf0e9118a68471b41558b46a91f40  tests/file-names.test.ts
12a497d1a9009d62fafaf94ea59f88964468accded96b4ccf7a6726a6a463f9c  tests/history.test.ts
ce66e434d7152b3eb844b03f715ecbea29ba94cbd57e41506b8b2ad396e1b55f  tests/images.test.ts
813383d9b55026cd5f9cb9dd8f551fe96bac0932ad9ae8a62a3e6318f7f718bb  tests/merge.test.ts
b48976fe59eeb83fd2a8042039387e8096c79883b676af62beabaf28cae84d28  tests/operation-state.test.ts
ea0992aa7c91cd65e96d44f9dc6e984c174c72e0efdc1163deda5c4c8979fe92  tests/text.test.ts
64a52590b5d1a3eb3c509bdea7c64769405ce36fc8a2631b192ed5245275f582  tests/validation.test.ts
16ae4d8a155ca645cfd3093568273b6a03ad1463a00750f281e31391ab69c858  tests/zip-security.test.ts
fee7cca3638d7fd3b15b860d9cd438173796c8136579907d15a433f990869495  tsconfig.json
5245f4f6d0547e91aadbac1a7a9a6b7fbeff3ce2716e83e34f640dce0113fad6  vite.config.ts
````

## `README.md`

````
# FileForge 5.5.2

FileForge — browser-only набор инструментов для локальной работы с файлами. В приложении четыре сценария: конвертация изображений, экспорт текста, создание ZIP и объединение UTF-8-текстовых файлов. Файлы не отправляются на сервер FileForge: обработка выполняется в текущей вкладке и выделенных Web Workers.

> **Статус поставки:** это подготовленная инженерная версия, но не подтверждённый production-релиз. В текущем комплекте намеренно отсутствует `package-lock.json`: в среде подготовки не удалось связаться с npm registry и создать достоверный lock-файл. До первой публикации необходимо выполнить установку зависимостей, зафиксировать lock-файл и пройти все release gates из этого README.

## Принципы продукта

- **По умолчанию — автоматический режим.** Если пользователь не задаёт имя или расширенные параметры, FileForge выбирает безопасные значения сам.
- **Настройки не мешают основному сценарию.** Пользовательское имя необязательно; качество изображений находится в сворачиваемых дополнительных настройках.
- **Содержимое не модифицируется незаметно.** TXT и Markdown сохраняют редакторский текст. Структурированные форматы добавляют только синтаксически необходимую оболочку.
- **Ошибка лучше некорректного результата.** Если приложение не может подтвердить тип, безопасность или целостность результата, оно не выдаёт его под неверным расширением.
- **Лимиты — часть архитектуры.** Их превышение объясняется до либо в процессе ограниченной обработки; приложение не пытается скрыть отказ запасным небезопасным путём.
- **Приватность по умолчанию.** Содержимое не сохраняется в истории и не отправляется на сервер FileForge.

## Функциональность

### 1. Изображения

Вход: PNG, JPEG, WebP, GIF, BMP (стандартные DIB 40/52/56/108/124) и SVG. Выход: PNG, JPEG и WebP. Преобразованные изображения помещаются в ZIP.

- Определение типа по сигнатуре, а не только по расширению или MIME из браузера.
- Сопоставление расширения с фактическим форматом.
- Проверка структуры IHDR/CRC PNG, стандартного DIB-заголовка и pixel offset BMP, RIFF/chunk-размеров WebP, таблицы SOF JPEG, размеров до декодирования и повторная проверка реальных размеров `ImageBitmap` в Worker.
- SVG очищается DOMPurify; при отсутствии санитайзера или сомнительной структуре файл отклоняется.
- Одно изображение декодируется и обрабатывается за раз. Предварительную проверку партии можно отменить без потери ранее добавленных файлов.
- Проверяется фактический MIME после кодирования; неподдерживаемый кодировщик не подменяется PNG.
- Точное определение дублей SHA-256 используется только для файлов до 8 MiB. Для больших изображений хеширование пропускается, чтобы не создавать дополнительную крупную копию в памяти.
- Неудачные изображения перечисляются отдельно; ZIP содержит только успешно преобразованные файлы.
- Анимированные GIF/WebP преобразуются в статичное изображение; сохранение анимации не обещается.

### 2. Текст в файл

Форматы: TXT, Markdown, HTML, JSON, CSV и XML.

- TXT и Markdown содержат ровно введённую строку: без даты, заголовка, подписи FileForge, счётчиков или других добавлений.
- HTML отображает исходный текст внутри минимального документа; специальные символы экранируются и не интерпретируются как разметка.
- JSON хранит содержимое как одну JSON-строку.
- CSV хранит содержимое в одном корректно экранированном поле. Значения, начинающиеся с `=`, `+`, `-` или `@`, некоторые табличные редакторы могут интерпретировать как формулы. FileForge сохраняет исходное значение без добавления апострофа, поэтому не открывай непроверенный CSV в табличном редакторе.
- XML помещает содержимое в корневой элемент `document`; недопустимые для XML 1.0 символы отклоняются вместо удаления.
- Непарные UTF-16-суррогаты отклоняются, чтобы браузер не заменял их незаметно на `U+FFFD`.
- Текстовый файл формируется в Web Worker. Статистика редактора пересчитывается с короткой задержкой после набора, чтобы не обходить всю строку на каждый символ при больших вставках. Для операции без измеримого промежуточного прогресса используется неопределённый индикатор, а не искусственные проценты. При CSV-экспорте показывается предупреждение о формульной интерпретации табличными редакторами; исходный текст не изменяется.

### 3. ZIP-архиватор

- Произвольные типы файлов в рамках лимитов.
- Пользовательские и автоматически создаваемые папки; пустые папки сохраняются.
- Автораскладка по типам файлов.
- Дубликаты путей разрешаются детерминированно.
- Конфликты типа «файл с именем `Docs` и папка `Docs/`» предотвращаются: конфликтующее имя файла получает суффикс.
- ZIP создаётся в Worker; итоговые MIME и размер перепроверяются до скачивания.
- ZIP-библиотека формирует результат в памяти, поэтому расширенные пределы могут требовать значительного объёма оперативной памяти устройства.

### 4. Объединение текстовых файлов

- Поддерживаются выбранные UTF-8-файлы и текстовые записи внутри обычных ZIP.
- ZIP предварительно проверяется до извлечения.
- Поддерживаются методы STORE и DEFLATE, если браузер имеет `DecompressionStream('deflate-raw')`.
- Фактический объём распаковки ограничивается потоком; проверяется CRC32.
- Один ZIP импортируется атомарно: приложение не добавляет часть записей из архива, если другая выбранная текстовая запись повреждена или имеет неверную UTF-8-кодировку.
- Неподдерживаемые форматы перечисляются как пропущенные; пользовательские файлы не меняются.
- Порядок файлов можно менять. Включение имён в результат — отдельная настройка.
- Подготовка и ZIP-импорт работают в Worker, а итоговый экспорт формируется в отдельном Worker.

## Имена файлов

Поле имени необязательно. Пустое поле означает автоматическое имя, которое показывается в предварительном просмотре и сразу обновляется при смене формата; это же имя используется при скачивании. После операции автоматически предлагается новое имя для следующего запуска. Если имя задано вручную, выбранный формат определяет расширение. Известное конфликтующее расширение заменяется с предупреждением; имя вида `report.v2` сохраняется как название версии, а не ошибочно обрезается до `report`.

Имена нормализуются по NFC, ограничиваются по размеру UTF-8, проверяются на управляющие символы, bidi-контроли, пути и зарезервированные системные имена. Содержимое самого пользовательского документа этими правилами не изменяется.

## Ограничения по умолчанию

Профиль ёмкости восстановлен по исходной версии FileForge, которую автор опубликовал до модульной переработки. Первоначальные значения `MAX_FILES=150`, `MAX_FILE_SIZE=50 MiB`, `MAX_TOTAL_SIZE=400 MiB`, `MAX_TEXT_SIZE=10 MiB`, `MAX_CONSOLIDATED_SIZE=30 MiB`, `MAX_ZIP_INPUT=100 MiB`, `MAX_MERGE_FILES=100` и `CANVAS_MAX_DIM=8192` зафиксированы в исходном `index.html` в `FF.Core.CONFIG`. В этой версии они централизованно отображены в `src/core/config.ts`.

| Область | Восстановленный предел |
|---|---:|
| Конвертация изображений | 150 файлов; 50 MiB на файл; 400 MiB суммарно |
| Декодирование изображения | 65 535 px по стороне на входе; до 8 192 × 8 192 пикселей; до 8 192 px по стороне на выходе |
| SVG-вход | до 50 MiB, как и общий лимит одного изображения |
| Результат одного изображения | 450 MiB |
| ZIP изображений | 450 MiB результата |
| Создание ZIP-архива | 150 файлов; 150 папок; 50 MiB на файл; 400 MiB суммарно; 410 MiB результата |
| Текстовый ввод | 10 MiB UTF-8 |
| Текстовый результат | 70 MiB |
| Исходные файлы для склейки | до 100 файлов; 50 MiB на обычный файл; до 400 MiB суммарно |
| ZIP на вход склейки | 100 MiB на архив; до 100 файлов и 150 папок; 50 MiB на запись; до 400 MiB распакованного текста; коэффициент сжатия не выше 100 |
| Результат склейки | 30 MiB |
| История | 20 записей, до 32 KiB сериализованных метаданных |
| Качество JPEG/WebP по умолчанию | 92% (как в исходном коде) |

Дополнительные пределы выходных ZIP/изображений, папок, пиксельный preflight (теперь допускает полный квадрат 8 192 × 8 192, в отличие от прежнего 32-МП барьера), ограничение общего объёма merge и коэффициент распаковки — дополнительные защитные границы новой архитектуры. Они не меняют старые входные значения в сторону уменьшения. `MAX_TOTAL_SIZE=400 MiB` исходной версии использовался в загрузке изображений и архива. `MAX_FILE_SIZE=50 MiB` применялся также к обычным текстовым файлам и извлечённым записям при объединении.

Большие лимиты относятся к обработке **на устройстве пользователя**. FileForge не отправляет файлы на сервер, поэтому низкая загрузка сервера не снимает ограничения оперативной памяти, CPU и декодеров браузера. Рабочие потоки (Workers) сохраняют отзывчивость интерфейса, но не создают дополнительную память. Если устройство не выдерживает операцию, она может завершиться ошибкой браузера/ОС даже до достижения лимита приложения.

Лимиты находятся в `src/core/config.ts`; видимые подсказки интерфейса используют те же значения из конфигурации, чтобы числа не расходились. Интегритет ZIP, проверка CRC32, коэффициент распаковки, безопасные пути, сигнатуры, отказ при неподдерживаемом формате и отмена операций сохранены независимо от увеличения лимитов.

## Архитектура

```text
src/
  core/       политики, лимиты, валидация, имена, ошибки, загрузки, ZIP parser
  engines/    прикладные сценарии и обработка форматов
  workers/    изолированное выполнение тяжёлых задач
  ui/         DOM, состояние, вкладки, тема и взаимодействие
  main.ts     небольшой composition root
  style.css   визуальная система

tests/        unit- и integration-тесты
e2e/          Playwright: реальные пользовательские сценарии, загрузки и axe
 docs/        архитектура, модель угроз, доступность, производительность, поддержка браузеров
scripts/      генерация SHA-256 манифеста
.github/      CI, GitHub Pages deploy и Dependabot
```

Основные границы:

- `core` не зависит от UI.
- `engines` не обращаются к DOM.
- `workers` являются адаптерами фонового протокола и не владеют UI-состоянием.
- `ui` отображает данные только через безопасные DOM API (`textContent`, свойства элементов, Blob).
- `main.ts` только собирает модули вместе и управляет глобальной очисткой.

Подробности: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md), [`docs/THREAT_MODEL.md`](docs/THREAT_MODEL.md), [`docs/THIRD_AUDIT_REPORT.md`](docs/THIRD_AUDIT_REPORT.md), [`docs/FOURTH_AUDIT_REPORT.md`](docs/FOURTH_AUDIT_REPORT.md), [`docs/FIFTH_AUDIT_REPORT.md`](docs/FIFTH_AUDIT_REPORT.md).

## Установка

Требуются Node.js 24.22.3 или новее и npm 11.19.1 или новее. `.npmrc` включает `engine-strict=true`: установка на неподдерживаемом Node/npm должна завершаться ошибкой, а не продолжаться с неподтверждённой средой.

После того как будет создан и проверен `package-lock.json`:

```bash
npm ci
npm run dev
```

Локальный Vite-сервер по умолчанию слушает только `127.0.0.1`. Не открывайте dev-сервер в локальную сеть через `--host 0.0.0.0`, если это не требуется и вы не понимаете сетевой риск.

Если `package-lock.json` ещё отсутствует, не создавайте его вручную. После добавления исходников в GitHub откройте **Actions → Prepare dependency lock → Run workflow**. Workflow использует закреплённые Node/npm, генерирует lock-файл, выполняет проверки, формирует SBOM и загружает artifact `fileforge-release-prerequisites`. Скачайте artifact, добавьте `package-lock.json` и обновлённый `MANIFEST.sha256` в репозиторий и закоммитьте их. После этого обычные CI и Deploy workflow смогут выполнять `npm ci`. Сам workflow подготовки зависимостей требует доступа GitHub runner к npm registry; его успех не гарантирован до фактического запуска.

## Команды качества

```bash
npm run format:check
npm run lint
npm run typecheck
npm test
npm run build
npx playwright install chromium firefox webkit
npm run test:e2e
npm run audit
npm run sbom -- ./fileforge-sbom.cdx.json
npm run manifest:write
npm run manifest:check
```

Полная локальная проверка:

```bash
npm run verify
```

`verify` запускает проверку манифеста, форматирования, линтер, typecheck, unit/integration tests, production build с проверкой production CSP, Playwright E2E и `npm audit` с блокировкой любых опубликованных уровней серьёзности.

## Тестовая инфраструктура

- Vitest: имена, валидация, экспорт, ZIP parser/CRC32/DEFLATE/data descriptors, импорт и создание ZIP, история и обработка изображений.
- Playwright: E2E выполняется по production-сборке через `vite preview`, а не по dev-серверу. Сначала запустите `npm run build`. Сценарии проверяют TXT с точными байтами, HTML escaping, автоматическое имя, склейка файлов, DEFLATE ZIP import, создание ZIP, image Worker, фактические скачивания, отмена задачи и узкий viewport.
- axe-core: автоматическая проверка серьёзных/критических нарушений доступности.
- CSP source tests: проверка, что localhost WebSocket доступен только в Vite serve mode, а production policy остаётся same-origin.
- Biome: форматирование и lint.
- GitHub Actions: lockfile guard, manifest, форматирование, lint, typecheck, unit tests, build, npm audit, E2E и CycloneDX SBOM. Отдельный manual workflow подготавливает lock-файл в совместимой среде.

Наличие тестов не означает, что они уже выполнены. Текущий статус последней фактической проверки приведён в [`docs/IMPLEMENTATION_STATUS.md`](docs/IMPLEMENTATION_STATUS.md).

## Разработка и выпуск

1. Выполните workflow `Prepare dependency lock`, скачайте artifact и закоммитьте `package-lock.json` вместе с новым `MANIFEST.sha256`.
2. Запустите все команды качества локально и в чистом CI.
3. Установите браузеры Playwright и устраните все реальные провалы.
4. Проведите ручной аудит клавиатуры, скринридера, контрастности, 200% zoom и 320 CSS px.
5. Проверьте текущие Chrome, Edge, Firefox и Safari на настольных системах, Chrome Android и Safari iOS на реальных устройствах.
6. Измерьте пиковую память, долгие задачи, отмену и повторные циклы на маломощном Android и настольном компьютере.
7. Просмотрите `npm audit`, создайте SBOM командой `npm run sbom` и обновите `MANIFEST.sha256`.
8. Только после этого публикуйте GitHub Pages через `.github/workflows/deploy.yml`.

## Границы гарантий

Абсолютное отсутствие багов невозможно гарантировать. Client-side validation не является антивирусом. Браузерный image decoder и сам браузер остаются внешней границей доверия. Приложение не может обещать, что ОС не завершит вкладку при экстремальном дефиците памяти. ZIP64, multi-volume, зашифрованные ZIP и ZIP с неподдерживаемой кодировкой имён отклоняются. GIF-анимация не сохраняется в статических конвертациях. PDF/DOCX и другие офисные форматы не входят в текущий scope.

FileForge не следует считать production-ready, пока release gates не пройдены в реальном npm/CI и на поддерживаемых браузерах/устройствах.


### Content Security Policy

Production HTML restricts `connect-src` and module Workers to the same origin. The Vite development server adds only the loopback WebSocket endpoint required for HMR; that exception is not part of the production build. The policy is delivered as a meta tag because GitHub Pages does not provide arbitrary response-header configuration from this repository. FileForge also refuses to initialize inside an iframe, but that is defense in depth only; a host with configurable headers should additionally set `frame-ancestors` (or `X-Frame-Options`) and the rest of the policy as HTTP response headers.
````

## `SECURITY.md`

````
# Security Policy

## Scope

FileForge is a browser-only file utility. The intended security boundary is the user's browser tab: selected files are processed locally and are not intentionally uploaded to a FileForge backend. This is not a guarantee that the browser, extensions, operating system, or network provider cannot observe local activity.

## Reporting a vulnerability

Do not publish exploit files or personal data in a public issue. Report the affected version, browser/OS, reproduction steps, expected result, actual result, and a minimized harmless test fixture. Remove private file contents before sharing diagnostics.

## Security design

- Validate file names, size, content signatures and format-specific structures before processing.
- Treat file extension and MIME type as hints, not proof of content.
- Reject unsupported ZIP encryption, ZIP64, methods, flags, unsafe paths and special files.
- Bound actual decompressed bytes and verify CRC32 before decoding text.
- Sanitize SVG and fail closed if the sanitizer is unavailable.
- Render user-controlled strings with `textContent` or format-specific escaping.
- Keep output and input limits conservative; do not raise limits without memory testing.
- Do not store file contents in history or persistent storage.

## Supported security guarantees and limits

No client-side application can guarantee zero vulnerabilities or prevent the browser/OS from terminating a tab under memory pressure. A successful parse is not proof that an arbitrary file is harmless. New parser edge cases and dependency advisories must be evaluated and added to the test corpus.

## Dependency response

Run `npm audit --audit-level=high`, review dependency updates, regenerate and commit `package-lock.json`, then rerun unit, browser and build checks before release.
````

## `biome.json`

````
{
  "$schema": "https://biomejs.dev/schemas/2.6.8/schema.json",
  "vcs": {
    "enabled": false,
    "useIgnoreFile": true
  },
  "files": {
    "ignoreUnknown": true,
    "includes": [
      "**/*",
      "!dist/**",
      "!node_modules/**",
      "!coverage/**",
      "!playwright-report/**",
      "!test-results/**"
    ]
  },
  "formatter": {
    "enabled": true,
    "indentStyle": "space",
    "indentWidth": 2,
    "lineWidth": 110
  },
  "linter": {
    "enabled": true,
    "rules": {
      "recommended": true,
      "correctness": {
        "noUnusedImports": "error",
        "noUnusedVariables": "error"
      },
      "suspicious": {
        "noExplicitAny": "error",
        "noArrayIndexKey": "off"
      }
    }
  },
  "javascript": {
    "formatter": {
      "quoteStyle": "single",
      "jsxQuoteStyle": "double",
      "semicolons": "always",
      "trailingCommas": "all"
    }
  }
}
````

## `docs/ACCESSIBILITY.md`

````
# Accessibility verification

The interface uses semantic landmarks, native labels, tab/tabpanel roles, keyboard arrow navigation, visible focus styles, polite live status regions, progress semantics, descriptive remove/reorder labels, a skip link, touch-sized controls, reduced-motion handling and forced-colors overrides.

`e2e/accessibility.spec.ts` runs axe-core against the initial view and checks keyboard tab navigation. The current automation is a baseline, not an accessibility certification.

## Manual release checklist

- Complete every workflow using keyboard only; confirm there are no keyboard traps.
- Check focus order and focus restoration after tab changes, errors, cancellation and asynchronous completion.
- Confirm screen-reader announcement of operation status, progress, validation messages and download fallback links using NVDA/VoiceOver/TalkBack where available.
- Check 200% browser zoom and 320 CSS-pixel viewport width without loss of functionality.
- Verify light and dark contrast with rendered colors, not only source tokens.
- Verify forced-colors/high-contrast mode and `prefers-reduced-motion`.
- Check that every input has a programmatic label and errors are associated with the relevant control.
- Review axe findings; document any accepted exception and rationale rather than silently disabling a rule.
````

## `docs/ARCHITECTURE.md`

````
# Architecture and engineering decisions

## Product boundary

FileForge is a static, browser-only application. It has no application server, account system, database, telemetry endpoint or remote file-processing service. Selected file bytes are processed in the user's browser tab or a dedicated Web Worker. The application cannot make claims about browser extensions, compromised browsers, operating systems or hosting infrastructure outside the repository.

The product has four user-facing workflows:

1. Image conversion to PNG, JPEG or WebP, then ZIP packaging.
2. Text export to TXT, Markdown, HTML, JSON, CSV or XML.
3. ZIP creation from selected files and folders.
4. Merging UTF-8 text files, including supported text entries inside conventional ZIP archives.

## Layer ownership

- `src/main.ts`: composition root only; imports the static template, initializes UI modules and registers application-lifecycle cleanup.
- `src/core/`: pure policies and bounded browser primitives: configuration, errors, validation, filename rules, metadata-only history, download URLs, worker protocol and ZIP preflight/extraction.
- `src/engines/`: application use cases and file-format operations. Engines do not access the DOM.
- `src/workers/`: isolated runtime adapters for image conversion, text export, archive generation and merge-input preparation.
- `src/ui/`: tab-specific rendering, state presentation, theme, operation coordination and user interaction.
- `tests/`: focused unit/integration tests.
- `e2e/`: browser-visible workflows and automated accessibility tests.

The design intentionally avoids a UI framework and backend. Direct DOM rendering is acceptable while the UI remains a small static application, but it is decomposed by feature. Introducing a framework should require a measurable product or maintenance benefit rather than fashion.

## Worker boundaries and concurrency

The UI owns the selected `File` objects and the single active heavy operation. Heavy work is performed in short-lived dedicated workers:

| Worker | Responsibility | Cancellation model |
|---|---|---|
| `image.worker.ts` | decode, validate post-decode dimensions, encode and ZIP successful images | worker message + termination by client; bounded worker timeout |
| `export.worker.ts` | text serialization and merge output generation | cancel message + worker termination |
| `archive.worker.ts` | ZIP generation with progress callbacks | AbortController observed during archive generation callbacks + termination |
| `merge-import.worker.ts` | bounded ZIP inspection, decompression, UTF-8 decoding and input preparation | AbortController observed between entries and during decompression + termination |

`src/core/worker-client.ts` centralizes worker lifecycle, message correlation, error/messageerror handling, cancellation, timeout and cleanup. Image conversion has a specialised protocol because it reports per-file failures as well as progress.

All full-screen workflows use a single-operation lock. Image preparation and merge/ZIP input preparation also count as active work, so a second CPU- or memory-intensive workflow cannot start while a batch is being inspected. Both preparation flows expose cancellation; cancelling image preparation discards that incoming batch atomically and keeps previously accepted images. The preparation state is reflected in the corresponding file list and `aria-busy` state. This avoids simultaneous ZIP/image jobs causing unnecessary memory peaks.

## Data-flow contracts

### Text export

- TXT and Markdown encode the editor value to UTF-8 without added headers, timestamps, author names, branding or statistics.
- HTML wraps escaped source text in a minimal page shell; it does not add visible headings or metadata.
- JSON serializes source text as one JSON string.
- CSV serializes source text as one quoted field. Spreadsheet applications may still interpret formula-leading values as formulas; the UI warns about this, while preserving source text exactly rather than silently prefixing an apostrophe.
- XML stores source text in a fixed `document` root and rejects XML 1.0-forbidden code points rather than deleting them.
- Unpaired UTF-16 surrogates are rejected before UTF-8 conversion because the browser encoding APIs would otherwise replace them.
- Output size is estimated before allocating the result string, then verified again on the resulting Blob.

### Output naming

Every output has an optional manual name. Empty means an automatically generated base name. The preview is refreshed when either the name or output-format selector changes, and the preview and actual download share the same generated value; after an output attempt, the UI offers a new name for the next run. The selected output format owns the extension. A known conflicting extension is replaced with a warning; a version-like dotted suffix such as `report.v2` is preserved. Path separators, control/bidi characters and reserved device names are normalized or rejected according to input context.

### Image conversion

Input type is determined from signatures where possible, not only from filename or browser MIME metadata. Signature, extension and format must agree. File dimensions are checked from format headers before decode; `ImageBitmap` dimensions are checked again in the Worker before allocating a canvas. The worker processes one image at a time, caps pixel count, verifies the actual MIME returned by `OffscreenCanvas.convertToBlob` and only adds verified outputs to the ZIP. Browser decoder safety remains an external boundary. GIF/WebP animation is not preserved when converted to static output. Only PNG/JPEG/WebP output is offered because Canvas does not guarantee GIF/BMP encoders.

### SVG

SVG source must be UTF-8, within the small SVG size budget, sanitized with the SVG profile and parsed as XML. DTD/entities, active elements, event attributes, external resource references and malformed root structures are rejected. DOMPurify is mandatory for SVG: unavailable sanitizer means fail closed. Sanitization is not a guarantee that every browser SVG implementation is free of vulnerabilities.

### ZIP creation

User filenames/folder names are normalized before insertion. Duplicate names are made unique deterministically. Folder paths are reserved before file names, and path-type collisions are avoided so a file cannot occupy a directory path required by another entry. Already-compressed extensions use STORE; other entries use DEFLATE. A stable timestamp is used to reduce nondeterministic metadata. JSZip creates the result in memory, so limits remain conservative and output size is checked after generation.

### ZIP import

A conventional ZIP is inspected before extraction. Unsupported ZIP64, multi-volume, encrypted, unsupported-method, unsafe-path, symlink/special-file, duplicate, overlapping and malformed entries are rejected. Central directory, local headers, flags, sizes and data descriptors must agree. Deflated entries are piped from a view over the original archive buffer through `DecompressionStream('deflate-raw')` into a buffer bounded by the already validated declared size, avoiding an extra full compressed-entry Blob copy; actual output length and CRC32 are checked before UTF-8 decoding. If the browser cannot perform this operation, import fails closed.

Each ZIP is imported atomically. No selected text entries from that archive are committed until every selected text entry passes extraction, size, CRC and UTF-8 checks. Unsupported non-text entries are reported as skipped rather than extracted.

## State and failure semantics

- UI state remains in `src/ui/state.ts`; the engine and worker layers do not mutate it.
- Only one major operation runs at a time. Input preparation uses independent guarded state.
- Worker clients have timeouts and clean up event listeners, workers and timers on all terminal paths.
- A result is announced only after the returned Blob's MIME, extension and configured size have been checked.
- Unsupported behavior is an explicit error, not a fallback that changes format or weakens validation.
- History is optional; it stores operation metadata only. Storage failures must not block file processing.
- All user-controlled strings are rendered through `textContent`, form values or format-specific escaping. The one `innerHTML` assignment inserts a compile-time static template with no user interpolation.

## Performance budgets

All budgets live in `src/core/config.ts`. Workers reduce main-thread blocking but do not make memory usage free: input Files, decoded pixels, JSZip buffers and output Blobs can coexist. Browser memory availability is not reliably observable. Do not increase limits without profiling representative low-memory Android and desktop devices.

## Deferred features

PDF/DOCX and other office formats, GIF animation preservation, File System Access API integration, persistent drafts, ZIP64 and legacy filename encodings are deliberate scope exclusions. They need explicit product requirements, threat analysis, browser compatibility decisions and tests before implementation.
````

## `docs/BROWSER_SUPPORT.md`

````
# Browser support policy

FileForge uses modern browser APIs and does not promise identical behavior in every browser version. Each operation checks the capabilities it requires and fails with an explicit message instead of producing an incorrectly typed result or weakening validation.

## Required capabilities by operation

| Capability | Operation | When missing |
|---|---|---|
| Module Web Workers | all heavy operations | refuse the operation; no main-thread fallback for large tasks |
| `createImageBitmap` + `OffscreenCanvas.convertToBlob` | image conversion | refuse image conversion |
| `DOMParser`, `XMLSerializer`, DOMPurify | SVG validation/sanitation | reject SVG; raster operations remain available |
| `CompressionStream` `deflate-raw` | test fixture generation only | not required at runtime |
| `DecompressionStream` `deflate-raw` | DEFLATE ZIP import | reject that archive; STORE ZIP import can still work |
| `crypto.subtle` | small-image duplicate detection | skip optional duplicate detection; do not reject an otherwise valid image |
| `crypto.randomUUID` | preferred operation IDs/history IDs | if unavailable, a non-cryptographic local identifier fallback is used; IDs are never security tokens |
| `URL.createObjectURL` | previews and downloads | cannot create browser download; user receives an explicit error if absent |
| localStorage | theme/history persistence | continue with system theme and in-memory defaults |

## Automated browser configuration

`playwright.config.ts` defines Chromium, Firefox, WebKit, Pixel 7 emulation and iPhone 15 emulation. These are automated browser contexts, not physical device certification. E2E tests that require optional APIs detect their absence and are marked skipped for that browser; a skip is not a pass for that capability and should be reviewed in the browser matrix.

## Manual release matrix

Before release, validate current stable Chrome, Edge, Firefox and Safari on desktop; Chrome Android and Safari iOS on physical devices. Include file chooser, drag/drop, actual download and fallback link, long-running operations, cancel, memory pressure, theme, keyboard navigation, VoiceOver/TalkBack, reduced motion, forced colors, 200% zoom and 320 CSS-pixel viewport.

Record browser version, OS version, device model, result, defect and reproducible steps in the release report. Do not claim support for an engine/device that has not been tested.
````

## `docs/FIFTH_AUDIT_REPORT.md`

````
# FileForge 5.4.2 — fifth audit follow-up

## Objective

This follow-up focused on the last release-readiness gaps rather than adding product features. The main goals were to make browser E2E exercise the exact production bundle and make the CI toolchain deterministic.

## Additional issues found and corrected

### 1. A non-enforceable Permissions-Policy meta tag created a false security signal

**Risk:** the source contained `meta http-equiv="Permissions-Policy"`. Permissions Policy is delivered as an HTTP response header; MDN documents the header and iframe `allow` attribute as its mechanisms, and the supported `meta http-equiv` values do not include Permissions-Policy. The tag therefore could not be relied upon to disable those capabilities.

**Correction:** removed the unsupported meta tag, added a regression test to prevent its reintroduction, and documented that the current app does not call camera, microphone, geolocation, payment or USB APIs. If a deployment needs a Permissions Policy, it must be configured by a host/CDN capable of sending response headers.

Sources: MDN [Permissions Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Permissions_Policy) and [meta http-equiv](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/meta/http-equiv).

### 2. Meta CSP cannot set frame-ancestors on GitHub Pages

**Risk:** the meta policy's `frame-src 'none'` restricts frames created by FileForge; it does not prevent another site from embedding FileForge. The required `frame-ancestors` control is unavailable in a meta CSP.

**Correction:** the application now refuses to initialize when `window.top !== window.self` and displays a clear message. This is defense in depth only; it does not replace the `frame-ancestors`/`X-Frame-Options` HTTP response headers a configurable host should set. A Playwright E2E case is prepared for framed use.

### 3. Browser E2E previously targeted Vite development mode

**Risk:** Playwright's web server used `vite --host`, which meant E2E verified the development server, including its HMR behavior, rather than the built bundle that GitHub Pages would publish. It could miss broken hashed asset paths, build-only behavior and production CSP regressions.

**Correction:** Playwright now starts `vite preview` on loopback. CI, Deploy and lockfile-bootstrap workflows run the production build before E2E. The test suite now exercises the actual `dist` artifact.

**Verification status:** configuration and workflow ordering were inspected and parsed; Playwright itself was not run because the package installation and browser binaries are unavailable in this authoring environment.

### 4. The npm toolchain was specified but not actively pinned in GitHub Actions

**Risk:** `actions/setup-node` selects Node but does not guarantee the project-specific npm version declared in `packageManager` and `engines`. A runner-bundled npm release could differ from the version used to create `package-lock.json`.

**Correction:** each workflow explicitly installs npm 11.19.1 and asserts both Node `v24.22.3` and npm `11.19.1`. CI and Deploy now check for `package-lock.json` before invoking `setup-node` with npm caching, so a missing lock produces the intended diagnostic rather than an early cache-key failure.

**Verification status:** workflow YAML parsed successfully; the GitHub-hosted workflow has not been run.

### 5. Production preview requires a completed build

**Risk:** changing Playwright from a dev server to `vite preview` means a standalone `npm run test:e2e` requires `dist` to exist.

**Correction:** README documents the required `npm run build` step; the release workflows build before E2E. The full `npm run verify` sequence also builds before starting Playwright.

## Existing code hardening rechecked in this pass

- Single-pass UTF-8/code-point counting avoids allocating a Blob and a copied character array on each text input event.
- History is read only after a serialized-size ceiling is checked; runtime validation rejects malformed metadata and history remains optional.
- ZIP merge validates aggregate compressed input before reading, limits the number/size of files and directories, bounds actual decompressed bytes and verifies CRC32.
- The ZIP parser rejects unsupported ZIP64, encryption, multi-volume archives, unsupported flags, unsafe names, path collisions, overlapping records and malformed descriptors.
- PNG IHDR CRC, GIF signatures, BMP DIB/pixel offsets, WebP RIFF/chunk lengths and JPEG SOF component tables are checked before native image decoding. The image Worker checks actual decoded dimensions again before canvas allocation.
- Worker operations have cancellation, timeouts and termination paths. Heavy workflows are serialized to reduce simultaneous memory spikes.
- Production CSP is same-origin for scripts, connections and Workers; Blob URLs are allowed only for locally created image previews/downloads. A post-build verifier checks the generated `dist/index.html` and a serve-only HMR exception is added by Vite only in development.
- The full UI template is static; user content is inserted through text/value properties or binary Blobs. No runtime user content is interpolated into `innerHTML`.

## Checks performed

- Strict static TypeScript check completed without diagnostics for application, tests, E2E and Vite/Playwright configuration, using the global TypeScript 5.8.3 compiler and temporary ambient declarations for unavailable external packages. This is not a run with the pinned TypeScript 7.0.2 and actual dependency type declarations.
- 29 independent runtime checks passed against transpiled core/engine modules under Node 22.16.0. The checks cover text metrics and exports, filename/path validation, image header parsing for PNG/GIF/BMP/JPEG/WebP, ZIP STORE/DEFLATE bounds and CRC, aggregate limits and history validation.
- The temporary runtime harness used a DOMPurify stub only to load the module in Node. It did not test real SVG sanitation or adversarial DOM payloads.
- Project JSON files and all GitHub Actions YAML files parse successfully. Project `.mjs` scripts pass `node --check`.
- Production CSP verifier positive/negative smoke checks passed against a temporary `dist/index.html` copied from source HTML. This verifies the checker logic, not a real Vite production build.
- Current source contains 95 Vitest unit/integration test declarations and 16 Playwright/axe E2E test declarations. Their presence does not establish that they pass.

## Not performed

- No `npm ci`; no authentic `package-lock.json` was generated because npm registry access was unavailable. A hand-written lockfile would not be trustworthy and was not created.
- No run with pinned Node 24.22.3/npm 11.19.1/TypeScript 7.0.2 and actual package declarations.
- No actual Vitest, Biome format/lint, Vite production build, npm audit or SBOM from an installed dependency graph.
- No Playwright run against the production preview; no browser-level axe results.
- No real JSZip dependency runtime verification in this environment; ZIP runtime fixtures were created independently with Node raw-DEFLATE.
- No physical Android/iOS, desktop browser matrix, screen-reader, low-memory, repeated-operation or memory-leak profiling.
- No production GitHub Pages deployment, response-header CSP or final network trace.

## Release checklist

- [x] Browser E2E configuration targets the production preview, not the dev server.
- [x] Release workflows build before running Playwright.
- [x] Node and npm versions are explicitly installed and asserted by each workflow.
- [x] Missing-lock detection occurs before npm cache setup in CI and Deploy.
- [x] Static TypeScript check completed in the available authoring environment.
- [x] 29 independent runtime checks completed successfully.
- [x] JSON/YAML parsing and Node syntax checks completed.
- [x] Production CSP verifier positive and negative smoke checks completed.
- [x] Removed unsupported Permissions-Policy meta declaration and added a regression test.
- [x] Added a framed-context initialization guard and a browser E2E case.
- [ ] Generate and commit a genuine `package-lock.json` from the pinned toolchain.
- [ ] Run `npm ci`, Biome, pinned typecheck, Vitest, Vite build and npm audit.
- [ ] Run all 16 Playwright/axe scenarios on the production bundle.
- [ ] Verify the published Pages artifact and production CSP/network behavior.
- [ ] Complete physical-device, accessibility and memory-pressure testing.

## Decision

**FileForge 5.4.2 remains a hardened engineering candidate, not a verified production release.** This pass closed tooling and E2E-targeting gaps in the source configuration, but it cannot substitute for running the pinned toolchain and browser matrix. No claim of Staff-level production certification is made.
````

## `docs/FOURTH_AUDIT_REPORT.md`

````
> Historical snapshot from the FileForge 5.3/5.4 audit cycle. Values and implementation notes in this report describe that earlier version; the active capacity policy is defined in `docs/LIMITS.md` and `src/core/config.ts` (5.5.2).

# FileForge 5.4.2 — fourth reliability and security audit

## Scope

This pass re-opened the 5.4 source tree and the earlier audit findings. The guiding decision was to remove avoidable attack surface and make release checks executable rather than add code for its own sake.

## Findings addressed

### 0. Raster image header validation was not equally strict across formats

**Finding:** PNG had an IHDR CRC check, but BMP validation did not confirm that the pixel-data offset was after the DIB metadata; WebP dimension parsing did not check the first image chunk length; JPEG SOF validation did not ensure that the component count matched the segment length.

**Change:** BMP preflight now accepts only standard DIB sizes (40, 52, 56, 108 or 124 bytes), requires the DIB header to fit the file and validates the pixel offset. WebP preflight checks RIFF length and the VP8X/VP8L/VP8 chunk minimum or exact size before reading dimensions. JPEG SOF preflight validates the component count and exact segment length. These checks reject malformed variants before native image decoding. Regression cases cover valid and malformed BMP, WebP and JPEG headers.

### 1. Production Content Security Policy was broader than necessary

**Finding:** the published HTML allowed WebSocket connections to localhost, `data:` images/fonts and blob Workers. The WebSocket exception is needed for local Vite HMR, not for the deployed application. Blob image URLs are used for local previews and downloads; Workers are emitted as same-origin module assets.

**Change:** production `index.html` now restricts `connect-src`, `worker-src` and `font-src` to `'self'`, allows only same-origin and Blob images, and disables form submission. A Vite plugin adds `ws://127.0.0.1:*` only when running the development server. The Vite server binds to loopback with a strict port. This does not replace response-header protections; GitHub Pages meta CSP cannot set `frame-ancestors`.

**Regression protection:** five Vitest source-policy tests check the production policy and the serve-only HMR exception. `scripts/check-production-csp.mjs` inspects the actual `dist/index.html` after a production build and makes the build fail if the policy contains a development WebSocket, `data:`, `unsafe-eval`, unexpected worker or network sources.

### 2. Dependency audit threshold was too permissive

**Finding:** `npm audit --audit-level=high` did not fail on low or moderate published advisories.

**Change:** the release audit gate now uses `--audit-level=low`. Any advisory severity causes a non-zero result and needs explicit review. The actual npm audit was not run in this environment because registry access and an installed dependency graph were unavailable.

### 3. Source manifest ordering depended on locale collation

**Finding:** `localeCompare(..., 'en')` is locale/ICU-sensitive. A generated hash manifest should not depend on the runner's locale implementation.

**Change:** manifest paths are now ordered using deterministic code-unit comparison. The manifest is regenerated from exact source bytes and verified before delivery.

### 4. ZIP central-directory parser work is bounded earlier

**Finding:** accepting and scanning the remainder of an archive after the merge file limit had been exceeded was unnecessary work.

**Change:** the parser rejects immediately on file entry 51, because the merge workflow supports at most 50 files. A regression test explicitly checks the 51st entry. The independent runtime harness also confirms the file-count ceiling.

### 5. Text-editor responsiveness

**Finding:** measuring UTF-8 size and code points on every input event could repeatedly traverse a multi-megabyte string.

**Change:** editor statistics are debounced by 220 ms. Export validation still occurs before creating a result, so debounce does not weaken the byte or Unicode limit.

### 6. ZIP merge temporary memory

**Finding:** extracted bounded ZIP entries were copied into an additional full-size ArrayBuffer solely for TextDecoder input.

**Change:** TextDecoder accepts the bounded Uint8Array directly. An abort check is performed after extraction and before decoding. Source files and bounded output buffers still coexist; no claim is made that the browser has a guaranteed memory budget.

### 7. Test cases that were testing the wrong limit

**Finding:** two JSON/HTML output-expansion tests originally supplied 9 MiB of input while the editor limit is 5 MiB. They would reject at the input boundary instead of verifying output expansion.

**Change:** test fixtures now use 5 MiB input, which fits the input ceiling but expands beyond the 25 MiB output ceiling. The expected output-limit assertion is now meaningful.

### 8. Dependency-lock bootstrap ordering

**Finding:** npm caching was enabled in the workflow whose first task is to create the lockfile. Cache-key discovery could fail before the lockfile existed.

**Change:** the prepare-lockfile workflow does not request npm caching until a lockfile is available. It generates the lock using the pinned npm, runs checks and uploads the lock, refreshed source manifest and SBOM as a reviewable artifact. This workflow has not been executed here.

## Reliability properties carried forward and rechecked

- Bounded file-count, per-file, aggregate, decompressed-output and decoded-pixel limits are centralized in `src/core/config.ts`.
- ZIP parser supports a deliberately small subset: conventional single-volume non-encrypted ZIP, STORE and DEFLATE, UTF-8/ASCII names. ZIP64, encryption, multi-volume, unsupported flags/methods and ambiguous names fail closed.
- ZIP entries are checked for header consistency, path traversal, file/directory collision, overlap, descriptor, actual output length and CRC32.
- ZIP import is atomic per archive; a corrupted selected text entry does not leave a partially imported archive behind.
- SVG sanitation fails closed when DOMPurify is unavailable and rejects DTD/entities and disallowed active/external references.
- Image headers are checked before native decoding; actual decoded dimensions are checked again before canvas allocation. Bitmap/canvas resources are released promptly.
- Image output MIME is checked; Canvas output is limited to PNG/JPEG/WebP. Animation preservation is not promised.
- TXT/Markdown preserve user text; HTML escapes it; JSON is one string; CSV is faithfully quoted but formula-like values produce a warning; XML rejects invalid XML 1.0 characters.
- User-controlled content is inserted into UI through DOM properties/text nodes, not interpolated into HTML. The only `innerHTML` assignment uses the fixed static application template.
- History is metadata-only, size-bounded and runtime-validated. Storage failures do not block file processing.
- Workers have timeout/cancellation/termination paths; heavy workflows are serialized; image-batch preparation cancellation is atomic.

## Checks actually performed

- Strict static TypeScript check across `src/`, `tests/`, `e2e/`, Vite and Playwright configuration: no diagnostics using globally installed TypeScript 5.8.3 plus temporary declarations for unavailable third-party packages. This is not the pinned TypeScript 7.0.2 compile with real library types.
- 29 independent runtime checks passed against transpiled core/engine modules under Node 22.16.0. ZIP DEFLATE fixtures use Node's built-in raw-DEFLATE implementation; real JSZip-generated archives were not tested here.
- Five CSP source-policy tests were added; they are present in the 95 declared Vitest cases but were not executed by Vitest.
- `node --check` passed for all project `.mjs` scripts.
- Project JSON files parsed. GitHub Actions YAML files parsed.
- The production CSP verification script was smoke-tested against the current source HTML copied into a temporary `dist/index.html`, and a deliberately broadened CSP was rejected. This is a test of the verifier only, not a Vite production build.
- Playwright is now configured to test the built production bundle through `vite preview`; CI/deploy build before E2E. The workflows install and assert the pinned npm version explicitly, and the missing-lock guard runs before npm cache setup.
- The final SHA-256 manifest and full-project ZIP were regenerated and independently checked after all source changes.

## Not verified — do not infer success

- No `npm ci`; no genuine `package-lock.json` is included.
- No real Vitest, Biome, pinned TypeScript 7.0.2, Vite production build or `npm audit` run.
- No SBOM generated from an installed final dependency graph.
- No Playwright/axe run in Chromium, Firefox or WebKit; the 16 E2E cases are prepared, not proven passing.
- No physical Android/iOS or low-memory device tests; no long-run memory profiling.
- No real DOMPurify adversarial SVG corpus test; the Node runtime harness used a stub only to load text/core modules.
- No deployed GitHub Pages CSP response-header or production network trace was verified.

## Release decision

**Status: hardened engineering candidate, not a certified production release.** The source now has stronger production CSP controls and a build-time CSP guard, a stricter audit threshold, a deterministic manifest generator, 95 unit/integration test cases and 16 browser E2E cases. However, the real dependency lock/install, all test runners, build, audit, browser matrix and device profiling remain external release gates. It would be inaccurate to claim verified Staff/Production quality until those gates pass and their evidence is reviewed.
````

## `docs/IMPLEMENTATION_STATUS.md`

````
# Implementation and verification status — FileForge 5.5.2

## Delivery scope

FileForge 5.5.2 is a browser-only TypeScript/Vite application with four workflows: image conversion, text export, ZIP creation and UTF-8 text merge. The UI is separated into focused modules; processing engines are isolated from DOM concerns; expensive operations use dedicated Web Workers.

The 5.5 capacity profile restores the original published application's large input values while retaining independent integrity and resource guards. The exact runtime values are defined in `src/core/config.ts` and documented in `docs/LIMITS.md`.

- Image input: PNG, JPEG, WebP, GIF, BMP and sanitized SVG. Output: PNG, JPEG and WebP. Animated sources are converted to a static image; animation preservation is not promised.
- Text export: TXT, Markdown, HTML, JSON, CSV and XML. TXT/Markdown preserve the user's entered string; structured formats add only the syntax required by the selected format.
- ZIP creation: conventional ZIP generated locally through JSZip, within configured per-file, aggregate, file-count, folder-count and output limits.
- ZIP import for merge: STORE and raw DEFLATE when `DecompressionStream('deflate-raw')` is available. ZIP64, encryption, multi-volume archives, unsupported filename encodings, unsupported flags and malformed structures fail closed.
- History stores bounded metadata only. File contents are not persisted in application history.
- The central folder-entry ceiling is shared by ZIP creation and ZIP import through one `MAX_ZIP_FOLDERS` constant (150).

## 5.5.2 changes from 5.5.1

- Fixed the reported ZIP import defect: folder entries are rejected only when `directoryCount > LIMITS.merge.maxFolders`; the message uses the same configuration value. The former hardcoded `100` is removed from active code.
- Added tests for exactly 150 explicit folder entries (accepted), 151 (rejected) and matching archive/merge folder configuration.
- Rejected malformed ZIP directory entries with non-zero data sizes, non-zero CRC32 or a compression method other than STORE. The bounded extractor repeats the directory metadata check if it is called with a supplied entry object.
- Fixed merge preflight so unsupported non-text entries in a ZIP do not count against the 100 supported-text-file output cap. The archive parser still independently enforces the total ZIP file-entry limit, and actual supported entries are counted again before they are committed.
- Centralized basename-based extension detection in `getFileExtension()`. Dots in parent paths no longer affect ZIP-entry extension recognition. Extensionless `Dockerfile`/`Makefile` and dotfiles are supported where the format allowlist explicitly includes them.
- Added runtime validation of text-export and merge-export Worker payloads. Unsupported formats, non-string text, invalid Unicode, inconsistent byte-size metadata and out-of-range file counts are rejected before result creation.
- Updated `THREAT_MODEL.md` so it no longer describes the superseded 5.4 reduced capacity profile.

## Checks actually performed for 5.5.2

- **Strict TypeScript source check:** passed with no diagnostics for all files under `src/`, using the globally installed TypeScript 5.8.3 compiler and temporary ambient declarations for unavailable external dependencies (`dompurify` and `jszip`). This verifies internal source typing but does not replace the pinned TypeScript 7.0.2 run against real package declarations.
- **Independent runtime harness:** 20 checks passed against transpiled core/engine modules under Node 22.16.0. Coverage included basename extension parsing, unknown runtime format rejection, non-string text rejection, merge metadata-size validation, merge file-count boundary, exact TXT output size, HTML escaping, ZIP STORE extraction, raw DEFLATE extraction, exactly 150 explicit ZIP directories accepted, 151 rejected with the configured message, malformed directory CRC rejection, forged STORE-size rejection before allocation, extraction bounds, CRC mismatch rejection and an integration case proving that an unsupported PNG entry does not consume the 100 supported-text merge slots.
- The runtime harness loads `validation.ts` through a temporary DOMPurify stub solely to permit Node module loading. It **does not** verify real DOMPurify SVG sanitization, native browser DOM parsing or image decoding.
- ZIP fixtures in the runtime harness were built using Node's built-in raw-DEFLATE implementation. This is not a substitute for testing ZIPs generated by the pinned JSZip package in a browser.
- The source contains **115 Vitest `it(...)` declarations** and **16 Playwright test declarations** at this delivery. Their presence is not evidence that the runners pass.
- The project manifest was regenerated and verified. The delivered ZIP was integrity-checked; every file in it was compared byte-for-byte with the project tree. The full-source Markdown was generated from every project file and checked for file coverage.

## Checks not executed / release blockers

- No `package-lock.json` is present. It was not fabricated manually.
- The authoring environment has Node 22.16.0 and npm 10.9.2, while the project intentionally pins Node 24.22.3 and npm 11.19.1. The npm registry/cache was not available, so the pinned toolchain could not be installed here.
- `npm ci`, pinned TypeScript 7.0.2, Vitest, Biome lint/format, Vite production build, post-build CSP verification, `npm audit` and SBOM generation were not executed.
- Playwright/axe was not run against Chromium, Firefox or WebKit. No physical Android/iOS or cross-browser check was performed.
- No real-device peak-memory, low-memory, repeated-operation, long-task or object-URL leak profiling was performed. Large browser-side limits can still lead to OS/browser-level tab termination; Workers do not create additional RAM.
- The final bundle was not deployed to GitHub Pages and no production response headers or deployed network trace were inspected.

## Reproducible release path

1. Run `.github/workflows/prepare-lockfile.yml` on a GitHub runner with access to npm registry. It uses the pinned Node/npm versions and creates a real lockfile instead of relying on a hand-written one.
2. Inspect the generated artifact, commit `package-lock.json` and regenerate/commit `MANIFEST.sha256`.
3. Require the normal CI workflow to pass: format, lint, typecheck, Vitest, Vite build, production CSP verification, Playwright/axe and npm audit.
4. Verify the deployed GitHub Pages build and run the device/memory matrix before treating the release as production-ready.

## Release decision

**Status: engineering candidate; not a verified production release.** The specific 5.5.1 ZIP-folder-limit mismatch and the additional source-level issues described above are corrected and covered by regression tests plus independent runtime checks. Do not describe FileForge 5.5.2 as Staff-level production-ready until the pinned dependency tree, real browser tests, security audit, deployed build and physical-device/resource checks are verified. Absolute zero-defect or zero-OOM guarantees are not possible for a browser-only application.
````

## `docs/LIMITS.md`

````
# FileForge 5.5.2 — active capacity limits

This document describes the active values in `src/core/config.ts`. The large input values restore the initial FileForge configuration from the original published `index.html`, `FF.Core.CONFIG` (original source: https://raw.githubusercontent.com/ismagilov99/fileforge/main/index.html, line 516; image and archive checks: lines 617 and 630; merge checks: line 640).

## Restored original values

| Original setting | Original value | Current mapping |
|---|---:|---|
| `MAX_FILES` | 150 | Image and archive item count: 150 |
| `MAX_FILE_SIZE` | 50 MiB | Image/archive per-file, merge direct-file and ZIP-entry ceilings: 50 MiB |
| SVG input | 50 MiB | Same as the restored image per-file ceiling; the earlier 5 MiB internal cap is removed. |
| `MAX_TOTAL_SIZE` | 400 MiB | Image/archive aggregate source bytes: 400 MiB |
| `MAX_TEXT_SIZE` | 10 MiB | Text editor UTF-8 input: 10 MiB |
| `MAX_CONSOLIDATED_SIZE` | 30 MiB | Merged output: 30 MiB |
| `MAX_ZIP_INPUT` | 100 MiB | A single ZIP passed to merge: 100 MiB |
| `MAX_MERGE_FILES` | 100 | Merged source files: 100 |
| `CANVAS_MAX_DIM` | 8,192 px | Image output canvas dimension: 8,192 px |
| Image pixel preflight | 67,108,864 px | Allows the full 8,192 × 8,192 canvas area. |
| Input dimension preflight | 65,535 px per side | Additional resource guard; inputs are downscaled to at most 8,192 px per output side. |
| `MAX_HISTORY` | 20 | History records: 20 |
| `DEFAULT_QUALITY` | 0.92 | Default JPEG/WebP quality: 92% |

`MAX_TOTAL_SIZE=400 MiB` was used by the original image and archive input flows. `MAX_FILE_SIZE=50 MiB` was also used for direct text files and text entries read from ZIPs. The original merge flow did not define an aggregate input ceiling; FileForge 5.5 adds a 400 MiB aggregate cap as an explicit stability guard rather than leaving total imported memory unbounded. This aggregate cap is not represented as an original legacy value.

## Additional bounded output and integrity limits

| Area | Active value | Why it exists |
|---|---:|---|
| One converted image result | 450 MiB | Matches the ZIP-wide output ceiling, avoiding an unnecessary smaller per-image cap |
| ZIP of converted images | 450 MiB | Bounds the final generated Blob |
| Archive ZIP result | 410 MiB | Allows ZIP headers/directories above 400 MiB source data |
| Generated text file | 70 MiB | Accommodates up to 10 MiB input with worst-case HTML/XML/JSON escaping overhead |
| Total decoded merge text | 400 MiB | Prevents unbounded aggregate decompression before final assembly |
| ZIP compression ratio | 100:1 | Retained decompression-bomb guard |
| Image pixels before decode | 67,108,864 | Permits the full 8,192 × 8,192 canvas area |
| Image input side | 65,535 px | Allows large sources to be downscaled while retaining a separate pathological-dimension guard |
| Explicit archive folders | 150 | Bounds directory metadata and folder UI state |
| Explicit imported ZIP folders | 150 | Bounds central-directory parsing work |

The 400 MiB aggregate merge limit, 150-folder limit, output-specific limits, image pixel guard and source-side dimension guard are additional caps in the new architecture. They do not reduce the original direct-file, ZIP-input, file-count, text-input or consolidated-output values.

## Client-side resource implications

The application processes files in the browser; files are not uploaded to a FileForge processing server. Consequently, low server load does not increase the RAM, CPU time or native decoder budget available to the user's browser tab. Workers keep long operations off the UI thread, but JSZip, decoded image bitmaps, output Blobs and browser internals still consume device memory. An operating system or browser can terminate a tab before an application limit is reached.

For that reason, FileForge retains hard upper bounds, preflight validation, streaming decompression, CRC checks, path validation, cancellation and fail-closed behavior. Restoring the old capacity values does not disable these independent protections. If a device cannot complete a maximum-size operation, the application should show a controlled error whenever the browser remains able to report it; no web application can guarantee recovery from OS-level out-of-memory termination.

## Source of truth

- Runtime values: `src/core/config.ts`.
- Archive folder validation: `src/engines/archive.ts` and `src/ui/archive-tab.ts`.
- ZIP import directory limits: `src/core/zip-security.ts`.
- UI limit hints are generated from `LIMITS`, not separately hard-coded.
- Regression tests: `tests/config.test.ts`, `tests/images.test.ts`, `tests/archive.test.ts`, `tests/zip-security.test.ts` and `tests/text.test.ts`.
````

## `docs/LIMIT_RESTORATION_REPORT.md`

````
# FileForge 5.5.2 — limit restoration report

## Source of truth

The restored values were read from the original repository source, not guessed from a prior assistant-generated archive: `https://raw.githubusercontent.com/ismagilov99/fileforge/main/index.html`, `FF.Core.CONFIG` at line 516. The original feature handlers use those settings for image selection (line 617), archive selection (line 630) and merge processing (line 640).

The first assistant-generated `FileForge_5_rebuild.zip` was not the user's original codebase: its config had already reduced the image/archive aggregate limit to 100 MiB and merge direct-file/entry limits to 10 MiB. Those values were not used as the restoration source.

## Restored original values

| Original setting | Original value | Active mapping in 5.5.2 |
|---|---:|---|
| `MAX_FILES` | 150 | 150 image files / 150 archive files |
| `MAX_FILE_SIZE` | 50 MiB | 50 MiB per image/archive file, direct merge file and ZIP text entry |
| `MAX_TOTAL_SIZE` | 400 MiB | 400 MiB total image batch and archive source batch |
| `MAX_TEXT_SIZE` | 10 MiB | 10 MiB UTF-8 text editor input |
| `MAX_CONSOLIDATED_SIZE` | 30 MiB | 30 MiB merged output |
| `MAX_ZIP_INPUT` | 100 MiB | 100 MiB per ZIP selected for merge |
| `MAX_MERGE_FILES` | 100 | 100 merged text files |
| `CANVAS_MAX_DIM` | 8,192 px | 8,192 px maximum output canvas side |
| `MAX_HISTORY` | 20 | 20 history records |
| `DEFAULT_QUALITY` | 0.92 | 92% default JPEG/WebP quality |

## Additional guards retained

These are not represented as original legacy constants. They remain separate integrity/resource controls in the redesigned browser app:

- SVG size follows the 50 MiB per-image limit; the interim 5 MiB cap has been removed.
- Image preflight permits 67,108,864 pixels (8,192 × 8,192) and source sides up to 65,535 px before downscaling to the 8,192 px output limit.
- Image ZIP output is capped at 450 MiB; one converted output image can use the full 450 MiB output budget.
- Archive ZIP output is capped at 410 MiB to allow ZIP metadata above the 400 MiB input budget.
- Text output is capped at 70 MiB, enough for a 10 MiB source expanded by supported HTML/JSON/XML escaping.
- Merge has an additional 400 MiB aggregate source / decoded-text ceiling. The original merge workflow did not specify this aggregate ceiling; it is retained to bound browser memory rather than misrepresented as an original limit.
- Folder counts are capped at 150; the original code did not define an explicit folder-count limit.
- ZIP entry paths, CRC32, declared and actual decompressed sizes, compression ratio, UTF-8, image signatures, output MIME and operation cancellation remain validated.

## Server load versus browser resources

FileForge performs file processing locally in the browser. Therefore, a private GitHub Pages deployment or an idle server does not create extra RAM for the user's browser tab. Web Workers improve responsiveness but do not remove the memory required by source files, decoded pixels, decompression buffers and output Blobs. The restored legacy input ceilings are preserved while independent safety guards remain explicit. An operating system can still terminate a browser tab under memory pressure; no browser application can guarantee otherwise.

## Validation performed for this change

- Reviewed the current config and all active call sites for image, archive, text, merge, ZIP and SVG limits.
- Searched active runtime source and UI for stale 5 MiB SVG, 32 MP and earlier restrictive input-dimension limits; none remain.
- Ran a strict TypeScript check across `src` with temporary ambient declarations for unavailable external packages. This checks internal source typing but is not a substitute for the package's pinned dependency type declarations.
- Confirmed the environment has Node 22.16.0 / npm 10.9.2 while the project pins Node 24.22.3 / npm 11.19.1. Dependencies are not installed and `package-lock.json` is not available in this environment, so Vitest, Biome, Vite production build, Playwright and npm audit were not run.

## Checklist

- [x] Original constants verified against the original source file.
- [x] Image/archive file count, per-file and aggregate limits restored.
- [x] Text editor input limit restored.
- [x] Merge direct file, ZIP input, ZIP entry, file count and result limits restored.
- [x] Canvas output dimension and default quality retained.
- [x] 5 MiB SVG cap removed; SVG follows 50 MiB per-image value.
- [x] 32 MP preflight no longer rejects the full 8,192 × 8,192 image area.
- [x] User-visible hints read values from central config.
- [x] Regression tests assert the restored configuration and image pixel boundary.
- [ ] Run all package tests and browser checks with the pinned Node/npm toolchain.
- [ ] Measure memory and responsiveness on real target devices at the restored high limits.
````

## `docs/PERFORMANCE.md`

````
# Performance and memory policy

FileForge 5.5 restores the original large input capacities while retaining separate output, pixel, decompression and integrity guards. Expensive operations run in dedicated Workers. Workers protect interface responsiveness but do not eliminate memory usage: selected Files, decoded image, canvas, ZIP internals and output Blob may coexist.

## Memory-sensitive paths

- Image previews use object URLs and revoke them when an item is removed or the page closes.
- SVG inputs may be up to the restored 50 MiB per-image limit and are sanitized before use; sanitization temporarily requires a decoded text representation, so a large SVG can consume substantially more than its on-disk size. Images up to 8 MiB may be fully buffered for SHA-256 duplicate detection. Larger images skip hashing to avoid doubling large allocations.
- Raster dimensions are inspected from headers before decode and checked again from the actual `ImageBitmap` before canvas allocation.
- Image conversion is sequential: one decoded bitmap and one canvas are handled at a time.
- ZIP extraction preflights entry count, declared expansion and compression ratio, then decompresses each supported entry into a buffer bounded by validated size and verifies actual size/CRC32.
- ZIP creation uses JSZip and builds output in memory; the restored default ceiling is 150 files, 50 MiB per source file, 400 MiB aggregate input and 410 MiB output. Input and output may coexist; this is a deliberately large local-device budget, not a guarantee that every browser can complete it.
- Text-editor UTF-8/code-point statistics are debounced after input, avoiding a full multi-megabyte scan on every keystroke. Merge imports and output serialization run in Workers. The merge input cap is 100 selections / 400 MiB aggregate source bytes, each direct text file and ZIP entry is capped at 50 MiB, and total decoded text is capped at 400 MiB. The resulting strings and Blobs still consume memory; the final merged result remains capped at the original 30 MiB.
- Download object URLs are retained briefly to allow a manual fallback link, then revoked; they are also revoked on unload.

## Required profiling for the restored large limits

Measure peak memory, long tasks, CPU time, cancellation latency and object URL cleanup on at least one low-memory Android device and a desktop browser. Test maximum file count, maximum aggregate bytes, highly compressible input, incompressible input, maximum dimensions, cancellation at each stage, repeated operations and switching tabs while idle. The restored limits are already large; do not raise them further based only on desktop testing. Profile the maximum configured workload on the target devices before relying on it for critical work.

## Metrics to record

- Input bytes and item count.
- Time to validation, processing start, completion and cancellation.
- Largest decoded image pixel count.
- ZIP input size, declared and actual extracted bytes, entry count and compression ratio.
- Peak memory when tooling makes it available (do not infer exact memory from JS heap alone).
- Long tasks and main-thread responsiveness.
- Worker termination, rejected job and object URL counts.

Do not collect or transmit user file contents for performance telemetry.

## Restored default budgets (5.5)

- Images: 150 files, 50 MiB per input, 400 MiB aggregate; input dimensions up to 65,535 px per side and 67,108,864 pixels (the full 8,192 × 8,192 output area); canvas output dimension up to 8,192 px; 450 MiB per output image and 450 MiB total ZIP.
- Archive creation: 150 files, 150 folders, 50 MiB per file, 400 MiB aggregate and 410 MiB ZIP output.
- Text editor: 10 MiB UTF-8 input and 70 MiB generated result.
- Merge: 100 selected files, 400 MiB aggregate compressed/original input, 100 MiB per ZIP, 50 MiB per direct text file / ZIP entry, 400 MiB total decoded text, 100 compression-ratio ceiling and 30 MiB final result.
- History: 20 records and 32 KiB maximum serialized metadata.

These budgets restore the original larger allowances; they do not guarantee a tab will survive every browser/OS memory-pressure situation. Native image decoders and JSZip internals are outside the application's exact memory accounting. A server deployment does not add client-side memory because file processing remains local in the browser.
````

## `docs/SECOND_AUDIT_REPORT.md`

````
> Historical snapshot from the FileForge 5.3/5.4 audit cycle. Values and implementation notes in this report describe that earlier version; the active capacity policy is defined in `docs/LIMITS.md` and `src/core/config.ts` (5.5.2).

# FileForge 5.3.0 — отчёт второго углублённого аудита

**Дата проверки:** 24 ноября 2026 года  
**Объект:** исходный проект в этой поставке (`src/`, `tests/`, `e2e/`, конфигурация, документация и GitHub Actions). Это аудит предоставленного исходного дерева, а не подтверждение состояния опубликованного GitHub Pages сайта.

## 1. Резюме

Вторая итерация устраняет дополнительные дефекты логики, безопасности входных данных, управления операциями, мобильного UX и release pipeline. Проект структурирован по слоям `core / engines / workers / ui`, а `main.ts` оставлен composition root. Тяжёлые сценарии вынесены в отдельные Workers; для подготовки файлов предусмотрены отмена и общая блокировка пересекающихся ресурсоёмких операций.

При этом нельзя честно назвать эту поставку подтверждённым production-релизом или гарантированным кодом уровня Staff: среда подготовки не смогла получить npm-пакеты, поэтому не были выполнены установка по lock-файлу, сборка на закреплённых зависимостях, настоящие Vitest/Playwright/Biome проверки и npm audit. `package-lock.json` намеренно не создан вручную.

## 2. Проверка замечаний внешнего аудита

| № | Замечание | Результат | Комментарий |
|---:|---|---|---|
| 1 | Нет `package-lock.json` | **Не закрыто — блокер релиза** | Реестр npm недоступен. Lock-файл должен быть создан командой npm и проверен, а не сочинён вручную. CI и deploy прекращают работу при его отсутствии. |
| 2 | Не запускались `npm ci`, тесты и build | **Не закрыто — блокер релиза** | В этой среде недоступны точные npm-пакеты. Фактические команды с закреплёнными зависимостями не объявляются пройденными. |
| 3 | Node-тесты не подтверждают browser API | **Частично закрыто** | Добавлен Playwright E2E-набор; он не запускался из-за отсутствия установленных browser/node dependencies. |
| 4 | Нет cross-browser доказательств | **Подготовлено, не верифицировано** | Playwright projects конфигурированы для Chromium, Firefox, WebKit, Android Chromium emulation и iOS WebKit emulation. Реальные устройства и браузерные версии не проверены. |
| 5 | Монолитный `main.ts` | **Исправлено** | UI разбит на tab-модули, состояние, DOM helpers, историю, тему и координатор операций. `main.ts` выполняет инициализацию приложения. |
| 6 | Недостаточно тестов image Worker | **Частично исправлено** | Добавлен браузерный сценарий конвертации PNG через Worker с проверкой PNG-сигнатуры результата. E2E не запускался. |
| 7 | Мало тестов создания ZIP | **Расширено** | Есть тесты чтения архива, пустых папок, дублирующихся имён, коллизии file/directory, детерминированной даты, отмены и ограничений. Добавлена проверка CRC при чтении тестового результата. |
| 8 | Нет реального DEFLATE-теста | **Исправлено в тестовом наборе** | `zip-security.test.ts` создаёт реальный DEFLATE-поток через `CompressionStream('deflate-raw')` и проверяет распаковку/CRC. Дополнительно пройден отдельный runtime harness в Node 22.16.0. |
| 9 | Двойная SVG-санитизация | **Исправлено в предыдущей итерации** | SVG очищается один раз и далее передаётся как безопасно подготовленный файл. DOMPurify обязателен; при отсутствии защиты применяется fail-closed. |
| 10 | Дедупликация изображений по имени и размеру | **Исправлено** | Для файлов до 8 MiB используется SHA-256 по содержимому. Для больших файлов дорогое хеширование пропускается; эвристика по имени/размеру не применяется. |
| 11 | Нет общего менеджера тяжёлых операций | **Усилено** | Общая проверка активной работы учитывает конвертацию, архивирование, экспорт, подготовку изображений и импорт/подготовку объединения. |
| 12 | Нет линтера/форматтера | **Подготовлено** | Добавлен Biome и команды `lint`, `format`, `format:check`. Фактически не запускались без npm dependencies. |

## 3. Дополнительные дефекты, обнаруженные при повторном анализе

| Область | Найденный риск | Изменение |
|---|---|---|
| Имена | `report.v2` мог ошибочно обрабатываться как расширение | Версионный суффикс сохраняется; известные конфликтующие расширения заменяются расширением выбранного формата. |
| Предпросмотр | После смены TXT/JSON/MD/CSV формат в preview имени мог оставаться старым | Предпросмотр теперь обновляется при вводе имени и при смене селектора формата. Добавлен E2E-сценарий. |
| PNG | Одной сигнатуры PNG недостаточно, если первый блок не является IHDR | До декодирования проверяются длина IHDR и его тип; добавлен регрессионный тест. |
| ZIP | Предел в 100 папок фактически не проверял число явных directory entries | Добавлен отдельный счётчик и отказ после 100 записей папок. |
| ZIP-архиватор | Файл `Docs` мог конфликтовать с папкой `Docs/` | Папки резервируются до вставки файлов; конфликтующее имя файла получает детерминированный суффикс. |
| ZIP-память | Промежуточный `Blob` копировал сжатый фрагмент перед DEFLATE | DEFLATE теперь получает исходное представление диапазона архива через однокомпонентный `ReadableStream`; выход остаётся ограниченным буфером. |
| ZIP-надёжность | Не все операции создания/импорта покрывались регрессиями | Расширены STORE/DEFLATE, CRC32, data descriptor (signed/unsigned), повреждённые заголовки, traversal, коллизии, лимиты и отмена. |
| CSV | Корректное quoting CSV не защищает от формульной интерпретации Excel/табличными редакторами | Добавлено заметное предупреждение для значений с `=`, `+`, `-`, `@`. Исходные данные намеренно не переписываются и не получают скрытый апостроф. |
| Отмена | Можно было отменить финальную обработку, но не подготовку новой партии изображений | Добавлена отмена preflight и хеширования; незавершённая партия не добавляется, предыдущие выбранные файлы остаются. |
| Конкурентность | Подготовка изображений/ZIP могла сосуществовать с другой тяжёлой операцией | Подготовительные этапы входят в единый lock. |
| Drag & Drop | `dragleave.relatedTarget` не всегда является `Node` | Перед вызовом `contains()` проверяется тип цели события. |
| История | Ошибка localStorage/quota не должна мешать основному сценарию | Добавлен тест отказа хранилища; история остаётся опциональной и содержит только метаданные. |
| Идентификаторы | `crypto.randomUUID()` может отсутствовать в старых/ограниченных контекстах | Добавлен fallback для локальной корреляции задач и UI. Он прямо задокументирован как не криптографический и не предназначен для токенов безопасности. |
| Индикаторы | Для операций без измеримого прогресса нельзя показывать выдуманные проценты | Используется неопределённый индикатор; у progressbar добавлены семантические роли/имена. |
| Мобильный layout | E2E мог измерять ширину до открытия страницы и не фиксировал узкую ширину | Тест сначала открывает FileForge и явно задаёт viewport 320×800. |
| Публикация | Deploy workflow мог не повторять E2E release gate | Deploy теперь также устанавливает браузеры Playwright и запускает E2E до публикации. Удалён npm cache setup до появления lock-файла, чтобы явная проверка отсутствия lock была понятной и первой. |

- Дополнительно после первичной версии отчёта усилен ZIP-архиватор: общий лимит 100 уникальных папок теперь учитывает и явно созданные директории, и папки, назначенные файлам. Добавлен регрессионный тест на совокупный лимит.

## 4. Архитектурные и UX решения, зафиксированные в коде

- **Автоматический основной сценарий:** если имя не задано, генерируется имя, показываемое в preview; расширение принадлежит выбранному формату. Дополнительные поля и настройки не обязательны.
- **Точность содержимого:** TXT/Markdown получают только текст редактора; HTML/JSON/CSV/XML формируют минимально необходимую структуру формата. Никаких автоматически добавленных даты, брендинга, заголовков и статистики.
- **Fail-closed:** неподдерживаемый кодировщик, отсутствующая SVG-защита, некорректный MIME, невозможность безопасно распаковать ZIP или превышение лимита приводит к явному отказу, а не к неверному успешному результату.
- **Изоляция:** обработка изображений, генерация ZIP, экспорт и подготовка ZIP/текста для объединения вынесены в Workers.
- **Ограничения:** счётчики файлов, per-file, aggregate, pixel, output, decompression, compression ratio и ZIP path checks находятся на границе обработки, а не только в подсказках интерфейса.
- **Приватность:** нет приложения-сервера, телеметрии или сетевого API обработки файлов; пользовательские данные не записываются в историю. История хранит только метаданные в localStorage.
- **Интерфейс:** спокойные тёмная/светлая/системная темы, адаптивные панели, touch targets, фокус, клавиатурная навигация, reduced motion и forced-colors стили.
- **Доступность:** axe проверяется для каждого основного tab panel в E2E; это автоматическая базовая проверка, а не замена ручному аудиту скринридерами.

## 5. Дополнительная проверка цепочки поставки

- Проверена текущая рекомендация GitHub Security Advisory `GHSA-p4f5-76q4-ffq7` для Vite. Advisory опубликован 10 ноября 2026 года и сообщает о критическом RCE при сетевой экспозиции Vite dev server; уязвимый диапазон включает Vite `8.3.0`–`8.3.6`, исправленная версия ветки — `8.3.7`. В `package.json` закреплён Vite `8.3.8`, то есть версия выше исправленной. Источник: https://github.com/vitejs/vite/security/advisories/GHSA-p4f5-76q4-ffq7 .
- Несмотря на закреплённую исправленную версию, `dev` и `preview` теперь слушают только `127.0.0.1` по умолчанию. Сетевую экспозицию можно включить явно, но это не должно быть поведением по умолчанию.
- Проверена документация npm `sbom --help` для npm `10.9.2`: команда не предоставляет `--output-file`. Исправлен скрипт на стандартный вывод с перенаправлением в `docs/sbom.cdx.json`. Сам SBOM не был создан, поскольку для него требуется установленное дерево зависимостей/lockfile.
- Исправлена документация поддержки браузеров: удалено дублирование слова `preferred`.

## 6. Проверки, действительно выполненные в среде подготовки

1. **TypeScript static check:** глобальный TypeScript 5.8.3, strict flags, временные ambient declarations для отсутствующих внешних пакетов. Команда:

   ```bash
   tsc --noEmit --strict --target ES2022 --lib ES2022,DOM,DOM.Iterable --module ESNext --moduleResolution Bundler --skipLibCheck --noUnusedLocals --noUnusedParameters --noFallthroughCasesInSwitch --noImplicitOverride --noPropertyAccessFromIndexSignature --verbatimModuleSyntax --moduleDetection force /tmp/fileforge-stubs.d.ts $(find src tests e2e -name '*.ts' -print) vite.config.ts playwright.config.ts
   ```

   Результат: без диагностик. **Ограничение:** это не проверка с TypeScript 7.0.2, реальными Vite/Vitest/Playwright типами или реальными типами JSZip.

2. **9 самостоятельных runtime-проверок Node 22.16.0:** dotted filename, dotfile, reserved Windows name, id uniqueness, STORE extraction + CRC32, реальная DEFLATE распаковка + CRC32, signed/unsigned descriptors, traversal rejection, abort handling. Все пройдены.

3. **13 runtime-assertions текстового/merge движка:** точное равенство исходной строки для TXT/MD, HTML escaping и отсутствие инъекции/метаданных, JSON round-trip, CSV quote escaping, отказ XML от запрещённого control, лимит текста, порядок и escaping объединённых TXT/HTML/JSON. Все 13 проверок/assertions пройдены. Для загрузки модуля в Node использована временная тестовая заглушка DOMPurify; реальная DOMPurify не запускалась.

4. `node --check scripts/generate-manifest.mjs` выполнен успешно.

5. Репозиторий содержит **71 unit/integration test declarations** и **14 Playwright E2E/accessibility test declarations**. Это количество исходных тестовых сценариев, а не число успешно выполненных Vitest/Playwright тестов.

## 7. Не закрытые release blockers и остаточные риски

- **Lockfile/reproducibility:** `package-lock.json` отсутствует. Нельзя запускать CI/deploy и называть поставку воспроизводимой, пока lock не сгенерирован npm и не закоммичен.
- **Настоящие npm checks:** не выполнены `npm ci`, `npm run format:check`, `npm run lint`, `npm run typecheck` с закреплённым TypeScript, `npm test`, `npm run build`, `npm run test:e2e`, `npm run audit` и `npm run sbom`. Причина — npm registry был недоступен во время подготовки.
- **Кросс-браузерность:** конфигурация Playwright покрывает Chromium/Firefox/WebKit и мобильную эмуляцию; фактические browser runs не выполнялись. iOS/Android эмуляция не заменяет физические устройства.
- **Браузерные декодеры:** проверка заголовков/размеров не устраняет все риски нативных PNG/JPEG/GIF/WebP/BMP декодеров. Браузер может выделить память до передачи управления приложению.
- **Память:** ZIP-генерация через JSZip остаётся in-memory. Worker улучшает отзывчивость, но не устраняет peak-memory. Лимиты нельзя повышать без профилирования слабых устройств.
- **ZIP dialects:** ZIP64, шифрование, многотомные архивы и неподдерживаемые кодировки намеренно отклоняются. Необходимы дальнейшее fuzzing и corpus testing.
- **CSV:** warning не обезвреживает формулы, поскольку FileForge сохраняет текст точно. Не открывай непроверенный CSV в spreadsheet-приложении; отдельный безопасный spreadsheet-export должен быть явной дополнительной опцией, которая меняет содержимое.
- **SVG:** санитайзер обязателен, но не является доказательством отсутствия всех browser SVG decoder vulnerabilities.
- **Нагрузка/утечки:** не выполнены профилирование пиков RAM, long tasks, многократных повторов и физического Android.
- **Юридическая комплектация:** в репозитории нет `LICENSE`. Выбор лицензии — решение владельца продукта; лицензия не добавлялась автоматически.
- **SBOM:** команда исправлена под npm 10.9.2, но фактический SBOM не генерировался без lockfile/установленного дерева зависимостей.

## 8. Release gate

Перед публикацией выполнить в чистой среде с Node 22.16.0 и npm 10.9.2:

```bash
npm install
# review package-lock.json, затем сохранить его в Git
npm ci
npm run verify
npm run audit
npm run sbom
npm run manifest:write
```

После генерации lock-файла повторно выполнить `npm ci` в чистом checkout и убедиться, что CI и deploy проходят. Затем вручную проверить Chrome/Edge/Firefox/Safari на настольных системах, Chrome Android и Safari iOS на физических устройствах, включая граничные файлы и отмену операций.

**Вердикт:** кодовая база значительно строже исходной версии и приблизилась к хорошим Senior engineering practices по декомпозиции, defensive programming, ресурсным лимитам и release discipline. Статус **Staff-level production-ready не подтверждён**: для этого не хватает reproducible build, реальных тестовых прогонов, security review, кросс-браузерных и физических device испытаний. Абсолютное отсутствие багов гарантировать невозможно.
````

## `docs/SIXTH_AUDIT_REPORT.md`

````
# FileForge 5.5.2 — sixth deep-audit report

**Scope:** the complete 5.5.1 source tree, the external review supplied by the owner, the current configuration, ZIP parser/extractor, merge engine, text export engine, unit/integration tests and active documentation.

## Executive summary

The owner-provided review identified a reproducible mismatch: ZIP import used a hardcoded folder ceiling of 100 while the active configuration and test expected 150. This was a real bug. It is fixed and covered by positive and negative boundary tests.

The additional pass found three more defects/risks in active code: (1) a ZIP merge precheck counted unsupported non-text entries against the supported-text output-file ceiling; (2) extension detection could be influenced by dots in a parent directory name; and (3) the text export Worker boundary relied too heavily on TypeScript types, although structured-clone messages are runtime data and can be malformed. These paths were hardened and regression tests were added.

## Findings and changes

### 1. ZIP import folder count diverged from configuration — fixed

**Before:** `src/core/zip-security.ts` rejected the 101st explicit directory entry and displayed a hardcoded 100. `src/core/config.ts`, `docs/LIMITS.md` and `tests/zip-security.test.ts` defined the active import limit as 150.

**After:** ZIP creation and ZIP import share `MAX_ZIP_FOLDERS = 150` through `LIMITS.archive.maxFolders` and `LIMITS.merge.maxFolders`. The ZIP parser compares against `LIMITS.merge.maxFolders` and interpolates that same value in its error text.

**Regression tests:** `tests/config.test.ts` asserts the two workflow values are equal and equal to 150. `tests/zip-security.test.ts` verifies exactly 150 explicit directory entries are accepted and 151 are rejected with the configured error text.

### 2. Unsupported ZIP entries consumed the merge text-file quota — fixed

**Before:** the ZIP merge preflight used every non-directory ZIP entry in its preliminary count, even though unsupported image/binary entries are skipped later. A ZIP with a single supported `.txt` and an unsupported `.png` could be rejected when the current merge list was at 99 files.

**After:** preliminary count uses only `TEXT_EXTENSIONS` entries, resolved with the shared basename extension helper. The parser still applies its independent total ZIP file-entry cap, and the import path checks the actual number of decoded supported text files again before committing the archive atomically.

**Regression test:** `tests/merge.test.ts` prepares 99 direct text files plus a ZIP containing one unsupported PNG and one supported TXT; the result has exactly 100 merged text files and one skipped entry.

### 3. Dots in parent directories corrupted extension detection — fixed

**Before:** extension parsing based on splitting the full path at `.` could misclassify `folder.with.dots/Dockerfile` and other extensionless basenames.

**After:** `getFileExtension()` isolates the basename before inspecting its suffix. It supports extensionless names only where the allowlist explicitly recognizes them (`Dockerfile`, `Makefile`, etc.) and retains dotfile behavior such as `.gitignore`. The helper is reused in validation, merge, text language detection and archive sorting.

**Regression tests:** `tests/file-names.test.ts`, `tests/archive.test.ts` and `tests/merge.test.ts` cover dotted parent folders, extensionless filenames and dotfiles.

### 4. ZIP directory record integrity — hardened

The central-directory parser now rejects directory entries containing non-zero compressed or uncompressed data, a non-zero CRC32 or a non-STORE method. `extractZipEntryBounded()` independently verifies the same metadata when it receives a directory entry object. This prevents malformed directory records from being silently treated as harmless empty folders.

**Regression test:** `tests/zip-security.test.ts` creates a directory record with a non-zero CRC and expects preflight rejection.

### 5. Runtime validation at the text/merge export boundary — hardened

`convertText()` explicitly validates that runtime text is a string and that the selected format is supported. `mergeTextFiles()` revalidates format, input array/count, the `includeNames` flag, item/name/content types, well-formed Unicode, UTF-8 byte-size metadata, per-entry size and aggregate size. This protects the Worker boundary from malformed structured-clone input or modified in-memory state; compile-time TypeScript declarations alone are insufficient for runtime data.

**Regression tests:** `tests/text.test.ts` includes invalid non-string payload, unsupported format and inconsistent byte-size cases.

### 6. Active threat-model language — corrected

`docs/THREAT_MODEL.md` no longer describes the 5.4 reduced file/aggregate/pixel budgets. It describes the restored original capacity values plus independent integrity checks and the remaining browser-native decoder memory limitation.

## Verification performed in this authoring environment

- Strict TypeScript 5.8.3 source check over `src/`: passed with temporary ambient declarations for external dependencies. This does not validate real package declarations or the pinned TypeScript 7.0.2 compiler.
- Independent Node 22.16.0 runtime harness: 20 checks passed. Tested text formats and invalid runtime payload, extension resolution, merge count/size validation, STORE and raw DEFLATE ZIP extraction, 150/151 explicit directory boundary, malformed directory CRC, forged STORE metadata rejection before copying, CRC mismatch and the 99-direct-text-plus-one-supported-ZIP-entry merge case.
- Vitest tests currently contain 114 `it(...)` declarations; Playwright contains 16 test declarations. Neither runner was executed.
- Full package installation/build/browser verification could not be performed: no `package-lock.json`, no cached declared packages, no npm registry access from the authoring environment, and local Node/npm are older than the versions pinned in the repository.
- ZIP, Markdown full-source export and `MANIFEST.sha256` are generated and cross-checked before delivery.

## Remaining release gates (not claimed as completed)

- Generate and commit a real `package-lock.json` with Node 24.22.3/npm 11.19.1 using the repository lockfile workflow.
- Run `npm ci`, `npm run check`, `npm run build`, `npm run test:e2e` and `npm run audit` on the locked dependency graph.
- Verify the production preview with Chromium, Firefox, WebKit and axe; check deployed GitHub Pages behavior.
- Profile large file/image/ZIP workloads on target devices and record peak memory, repeated-run behavior and cancellation cleanup.

## Conclusion

The specific folder-limit bug and three additional active-code issues are corrected. The active limit remains **150 explicit ZIP folders** for both archive creation and ZIP import; the test and user-facing message derive from the same configuration value. The project is an improved engineering candidate, not a verified Staff/production release until the remaining release gates are executed.
````

## `docs/THIRD_AUDIT_REPORT.md`

````
> Historical snapshot from the FileForge 5.3/5.4 audit cycle. Values and implementation notes in this report describe that earlier version; the active capacity policy is defined in `docs/LIMITS.md` and `src/core/config.ts` (5.5.2).

# FileForge 5.4.1 — third deep audit report

## Audit purpose

This pass starts from the 5.3 delivery and the external review supplied by the owner. The goal is not to increase code volume or force support for every format. The goal is to reduce failure modes, memory spikes, silent data changes and misleading success states. Unsupported or unverified behavior is deliberately rejected instead of receiving a fragile fallback.

## Findings addressed in this pass

### 1. Resource use in the text editor

**Finding:** UTF-8 byte and code-point statistics traversed the complete textarea value on every `input` event. With a multi-megabyte paste or repeated typing, this could trigger repeated long main-thread scans.

**Change:** the editor now debounces metric calculation by 220 ms. Export still validates synchronously in the Worker path before a result is created; the delay affects the informational counter, not data validation. The 5 MiB input limit remains unchanged.

### 2. ZIP central-directory work

**Finding:** declared file count was checked after scanning the central directory. The archive-level limit is low, so rejecting at the first excess file is simpler and bounds parser work earlier.

**Change:** the parser rejects as soon as it sees file entry 51 (the merge limit is 50 files). The existing total-entry, directory-entry, range and declared expansion checks remain in place. A regression test was added for file entry 51.

### 3. Avoidable memory copy during ZIP text import

**Finding:** after bounded extraction, the code copied each extracted `Uint8Array` into a new `ArrayBuffer` solely to pass it to `TextDecoder`.

**Change:** the UTF-8 decoder accepts the bounded `Uint8Array` directly. An abort check also runs between extraction and decoding. The original ZIP and bounded decoded entry are still in memory, but the additional copy of each entry is removed.

### 4. Incorrect output-expansion test fixtures

**Finding:** two tests intended to prove early rejection of JSON/HTML output expansion used 9 MiB input while the actual editor input ceiling is 5 MiB. They would fail at the input validator, not at the output estimator. Their expected error also referenced an obsolete 50 MiB limit.

**Change:** fixtures now use exactly 5 MiB source text, which is within the input ceiling. JSON control-character expansion and HTML quote escaping then exceed the real 25 MiB output ceiling. The tests assert the correct output-limit message.

### 5. Dependency lock bootstrap ordering

**Finding:** `actions/setup-node` in the lock preparation workflow was configured with npm caching even though the workflow's purpose is to create the first `package-lock.json`. Depending on setup-node behavior, cache-key discovery could fail before the lock-generation step.

**Change:** the bootstrap workflow no longer enables npm cache before the first lockfile is created. Normal CI and Deploy retain npm caching after the lockfile is committed and explicitly fail if it is absent.

### 6. History data boundary

**Finding:** `localStorage` is not a trusted database, and typed interfaces do not validate runtime values. History must remain optional and must not break file operations when storage is corrupt, oversized or quota-limited.

**Change carried forward and rechecked:** serialized payload length is checked before JSON parsing; individual records are validated for operation, timestamp, counters, filename, Unicode, path separators, controls and bidi controls. `saveHistory` validates caller data at runtime and ignores storage failures. History remains metadata-only.

### 7. Image decoder preflight and cleanup

**Finding:** image signatures alone are insufficient to bound decoder inputs. A malformed header may claim enormous dimensions or disagree with file structure.

**Change carried forward and rechecked:** PNG IHDR length/type and CRC are checked; GIF signature and logical dimensions are checked; BMP requires a supported DIB header; WebP RIFF length must match the file and recognized VP8 variants supply dimensions. The Worker checks actual decoded bitmap dimensions before canvas creation, processes one image at a time and closes the bitmap/resets canvas backing dimensions in `finally`.

**Residual risk:** the browser's native decoder may allocate memory before `createImageBitmap` resolves. Browser/OS memory use cannot be fully controlled by application JavaScript.

### 8. Text byte preservation and output shape

**Finding:** output wrappers and format-specific escaping can change representation; the product must distinguish exact text formats from structured formats.

**Change carried forward and rechecked:** TXT/Markdown contain only the entered text; malformed UTF-16 surrogates are rejected rather than silently replaced. HTML source text is escaped. JSON round-trips as one string. CSV quotes the field and warns about spreadsheet formula interpretation without mutating the user's value. XML rejects characters that XML 1.0 cannot represent.

### 9. Filename handling at the download boundary

**Finding:** validation at input widgets is not sufficient; the final download API is the last point before the browser receives a filename.

**Change carried forward and rechecked:** download names must be non-empty, bounded, well-formed Unicode, NFC-normalized and free of path separators, controls, bidi override/isolation characters and trailing dot/space. The chosen format owns the extension.

### 10. Production Content Security Policy

**Finding:** the static CSP permitted WebSocket connections to localhost in the published site, even though those connections are needed only for the local Vite development server. The policy also allowed `data:` images/fonts and blob workers although the app uses Blob URLs for image/download previews and same-origin module Workers.

**Change:** the production policy now uses `connect-src 'self'`, `worker-src 'self'`, `font-src 'self'`, `img-src 'self' blob:` and `form-action 'none'`. A Vite plugin adds the narrowly scoped `ws://127.0.0.1:*` source only in serve mode for HMR. The dev server binds to loopback and a strict port. The policy remains a meta CSP; hosting-level response headers and `frame-ancestors` still require deployment configuration and are not claimed.

### 11. Dependency audit gate

**Finding:** `npm audit --audit-level=high` allowed low and moderate advisories to pass the release gate.

**Change:** the release gate now fails for any published advisory severity (`--audit-level=low`). The actual audit still must run in the lockfile workflow and cannot be considered passed until it produces a result from the resolved dependency graph.

## Deliberate feature restrictions

The following behaviors are intentionally not implemented as fallbacks:

- GIF and BMP output through Canvas is not offered because the browser Canvas encoder does not guarantee those encoders. Input GIF/BMP may be rasterized to one supported static output.
- GIF/WebP animation is not preserved through static conversion.
- ZIP64, multi-volume and encrypted ZIP are rejected.
- ZIP DEFLATE import requires `DecompressionStream('deflate-raw')`; no unbounded or in-memory decompression fallback is used.
- Unsupported ZIP filename encodings and compression methods are rejected.
- Files are not uploaded to a FileForge backend; no server-side conversion is claimed.
- No antivirus/malware-scan claim is made.

These restrictions are deliberate reliability choices, not unfinished fallbacks.

## Checks performed for this pass

- Strict static TypeScript check completed without diagnostics using the globally available TypeScript 5.8.3 compiler and temporary external-package declarations. This does not validate against the pinned package compiler and actual library types.
- 25 independent runtime checks passed against transpiled core/engine modules under Node 22.16.0. The harness covers text encoding, file-name/path validation, image-header parsing, text exports, ZIP STORE/DEFLATE extraction, CRC mismatch, aggregate input rejection, bounded skip details and history.
- The text harness used a temporary DOMPurify stub solely to load the text/validation module. It did not test real SVG sanitization.
- All three GitHub Actions YAML files parsed successfully; package, TypeScript and Biome JSON configurations parsed; both project `.mjs` scripts passed Node syntax checks.
- The source tree, manifest and final ZIP must be checked after packaging; their exact results are recorded in the final delivery.

## Not verified — do not infer success

- Actual `npm ci`, lockfile resolution, real Vitest suite, Biome, Vite build, `npm audit` or SBOM.
- Actual Playwright/axe browser runs, including the newly added cancellation E2E case.
- Real JSZip-generated archives in an installed dependency environment; the independent runtime fixture uses Node's built-in raw DEFLATE.
- Real DOMPurify sanitization of an adversarial SVG corpus.
- Physical Android/iOS, Safari, Firefox, Edge, memory stress or production deployment checks.

The environment used for this pass could not connect to npm registry. The repository therefore has no genuine `package-lock.json`. The prepared GitHub Actions lock workflow is the supported reproducible path; it has not been executed yet.

## Final assessment

The third pass closes several correctness, resource-use and process defects and adds regressions for the most material ones. It improves the engineering candidate, but it does not certify Staff level, production readiness, or zero bugs. That requires a reproducible install, the real pinned toolchain, green CI, actual browser/device evidence, a reviewed dependency audit and measured memory behavior.
````

## `docs/THREAT_MODEL.md`

````
# Threat model and security boundaries

## Assets

- Original user file contents and filenames.
- Integrity of generated files, their extensions and MIME types.
- Browser tab availability and device memory.
- UI integrity against markup/script injection via filenames, text and archive paths.
- User privacy: FileForge should not transmit selected file content to a FileForge backend because no backend is part of this application.

## Trust assumptions and limits

- Selected files, archive entries, file names, MIME metadata and text are untrusted input.
- Browser, operating system, browser extensions, hosting provider and downloaded application bundle are outside the application's complete control.
- Client-side validation is not malware scanning and does not prove that a file is safe for a browser-native decoder.
- A browser or OS may still terminate a tab under memory pressure. Free memory is not reliably queryable across target browsers.
- No client-side app can credibly promise zero defects or complete protection against all malformed inputs.

## Threats and controls

| Threat | Current controls | Residual risk |
|---|---|---|
| Misleading MIME/extension | Signature detection for supported image and ZIP types; extension-to-signature check; result MIME verification | Magic signatures do not prove full format validity; native decoders remain complex attack surfaces |
| SVG active content | DOMPurify SVG profile; forbidden active tags/attributes; reject DTD/entities, external href/src and non-fragment `url()`; fail closed | Sanitizer/browser SVG behavior evolves; corpus and dependency updates remain necessary |
| Path traversal | Reject absolute, drive, dot-segment and altered paths; normalize slash direction; reject control/bidi and unsafe names | ZIP has many dialects; unsupported features are rejected, parser needs ongoing fuzz/regression tests |
| File/directory collision | Detect duplicates, ancestor conflicts, path overlap; archive creation reserves directories before file names | Platform extraction tools may apply different case/Unicode normalization rules |
| Symlink/special file | Reject Unix symlink and special modes, reparse-point metadata | ZIP metadata differs between creator platforms and may be absent or ambiguous |
| ZIP bomb | Cap source archive size, file and explicit-directory entry counts, per-entry and aggregate declared output, compression ratio; stream actual decompression directly from the archive buffer into a prebounded output buffer; verify actual length and CRC32 | Source archive is buffered; browser decompression implementation and OS memory manager remain external |
| Corrupt/ambiguous ZIP | Validate EOCD, central directory, local headers, flags, sizes, data descriptors, ranges and CRC; atomic import | ZIP64, multi-volume, encrypted and unsupported encodings intentionally fail closed |
| Oversized image/decompression bomb | Restored capacity budgets from the original application, independent per-file/aggregate/output bounds, format-specific header checks including PNG IHDR CRC and WebP RIFF length, actual decoded bitmap dimensions, sequential Worker conversion, prompt bitmap/canvas cleanup | Browser decoder may allocate internally before bitmap dimensions are available; resource use is not fully controllable |
| Main-thread blocking | Workers for conversion, export, archive creation and merge ZIP input preparation | Image signature/header checks and SVG sanitation still execute on main thread; very large UI state lists can still cost time |
| HTML/script injection | UI text is inserted using `textContent`; HTML export escapes source text; static template contains no user interpolation; restrictive CSP | Future UI features must preserve this contract; CSP meta is not equivalent to a response header |
| Filename spoofing | NFC, UTF-8 byte caps, path/control/bidi cleanup, reserved names, format-owned extension | Actual save dialog behavior and platform-specific normalization are browser/OS controlled |
| Silent data corruption | Exact TXT/MD export, strict UTF-8, Unicode validation, MIME/size checks, ZIP CRC32 | Browser download managers and OS storage can fail outside app control |
| CSV formula injection after export | CSV is preserved as an exact quoted field; the UI warns about formula-leading values and does not mutate source data | CSV quoting does not prevent spreadsheet software from evaluating formula-like cells; users must verify untrusted CSV before opening it in spreadsheet software |
| History tampering/storage errors | Runtime schema validation; serialized payload cap; Unicode/path/control checks; `textContent`; metadata only; storage failures ignored | Same-origin malicious code can alter localStorage; history is not security-critical |
| Worker hangs | Worker timeout, cancellation and worker termination cleanup | A browser may hang or kill the whole tab before JS timeout executes |
| Dependency/supply-chain compromise | Pinned direct dependency versions, Dependabot, strict `npm audit --audit-level=low`, CI lockfile guard and SBOM generation | No lockfile in this handoff; release blocked until a lockfile is generated and reviewed; npm audit does not catch every issue |

## Content Security Policy

The production meta policy restricts scripts, connections, module Workers and fonts to the same origin; it permits Blob URLs only for local image previews/download-related image handling. The Vite development server adds a loopback-only WebSocket source solely for HMR while serving. The build fails if generated production HTML contains that development exception, a `data:` source or unexpected worker/network directives. Meta CSP cannot provide `frame-ancestors`; the app refuses to initialize inside an iframe as defense in depth, but a real `frame-ancestors` or `X-Frame-Options` response header remains preferable. `Permissions-Policy` is a response header, not a supported `meta http-equiv`; this static GitHub Pages project cannot enforce it here. The current application does not call camera, microphone, geolocation, payment or USB APIs. A host with configurable headers should add appropriate response-header policies.

## Resource budgets

All limits are centrally defined in `src/core/config.ts`. Do not raise limits based only on a desktop development laptop. Measure peak memory, time to first interaction, cancellation latency and repeated-operation behavior on low-memory Android and desktop browsers.

## Fail-closed rules

- Missing SVG sanitizer: reject SVG.
- Unsupported image encoder or mismatched MIME: reject output.
- Unsupported ZIP parser/decompression capability: reject ZIP import.
- Inconsistent local/central headers, data descriptor, file size or CRC: reject archive/entry.
- Invalid UTF-8 or malformed Unicode: reject instead of replacing characters.
- Limit exceeded: stop and explain; do not report success or silently drop bytes.
- Worker protocol failure or timeout: terminate worker and reject the operation.

Partial image batches are allowed only when individual images fail independently; each failed item is surfaced. ZIP import is atomic at archive granularity.

## Release security checklist

- Generate and commit `package-lock.json`; verify exact dependency resolution.
- Review `npm audit --audit-level=low` output; generate and review a CycloneDX SBOM and evaluate dependency updates.
- Run formatting, lint, typecheck, unit/integration tests, production build and Playwright E2E.
- Test ZIP data descriptors (signed and unsigned), DEFLATE, Unicode names, duplicate paths, traversal, symlinks, malformed headers, high ratios, bad CRC and truncation.
- Test SVG scripts, event handlers, external href/src, CSS URL, DTD/entities and `foreignObject`.
- Verify no file bytes are sent over network in browser DevTools.
- Review production CSP in the build output and verify the deployed origin response policy; GitHub Pages meta CSP does not set `frame-ancestors`.
- Test supported desktop/mobile browsers and real mobile devices.
- Profile memory, cancellation, repeated runs and object URL cleanup.

## Vulnerability reporting

Do not publish exploit files or private user data in a public issue. Use GitHub private vulnerability reporting/Security Advisories when available. Include affected version, browser/OS, minimal harmless reproduction and observed impact.
````

## `e2e/accessibility.spec.ts`

````
import { expect, test } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';

test('main view has no automatically detectable serious accessibility violations', async ({ page }) => {
  await page.goto('/');
  const results = await new AxeBuilder({ page }).analyze();
  const serious = results.violations.filter((violation) => ['critical', 'serious'].includes(violation.impact ?? ''));
  expect(serious, serious.map((item) => `${item.id}: ${item.help}`).join('\n')).toEqual([]);
});

test('tabs work with keyboard arrow navigation', async ({ page }) => {
  await page.goto('/');
  const imagesTab = page.getByRole('tab', { name: 'Изображения' });
  await imagesTab.focus();
  await page.keyboard.press('ArrowRight');
  await expect(page.getByRole('tab', { name: 'Текст в файл' })).toHaveAttribute('aria-selected', 'true');
  await expect(page.getByRole('tabpanel', { name: /Текст в файл/ })).toBeVisible();
});


test('all feature panels have no automatically detectable serious accessibility violations', async ({ page }) => {
  await page.goto('/');
  const tabs = ['Изображения', 'Текст в файл', 'Архиватор', 'Объединение'];
  for (const name of tabs) {
    await page.getByRole('tab', { name }).click();
    const results = await new AxeBuilder({ page }).analyze();
    const serious = results.violations.filter((violation) => ['critical', 'serious'].includes(violation.impact ?? ''));
    expect(serious, `${name}: ${serious.map((item) => `${item.id}: ${item.help}`).join('\n')}`).toEqual([]);
  }
});


test('refuses to initialize inside a framed page', async ({ page }) => {
  await page.goto('about:blank');
  await page.setContent('<iframe title=\"embedded FileForge\" src=\"http://127.0.0.1:4173/\"></iframe>');
  const embeddedApp = page.frameLocator('iframe').locator('#app');
  await expect(embeddedApp).toContainText('нельзя открыть внутри встроенного окна');
});
````

## `e2e/fileforge.spec.ts`

````
import { expect, test, type Download } from '@playwright/test';
import JSZip from 'jszip';
import { readFile } from 'node:fs/promises';

const utf8 = (value: string) => Buffer.from(value, 'utf8');

async function downloadedText(download: Download): Promise<string> {
  const path = await download.path();
  if (!path) throw new Error('Браузер не сохранил временный файл скачивания.');
  return readFile(path, 'utf8');
}

test.describe('FileForge user journeys', () => {
  test('exports exact TXT bytes and supports a dotted custom filename', async ({ page }) => {
    await page.goto('/');
    const source = 'Привет.\n\n<script>alert("x")</script>\n  trailing spaces  ';
    await page.getByLabel('Содержимое').fill(source);
    await page.getByLabel('Имя файла').fill('report.v2');
    const downloadPromise = page.waitForEvent('download');
    await page.getByRole('button', { name: 'Скачать TXT' }).click();
    const download = await downloadPromise;
    expect(download.suggestedFilename()).toBe('report.v2.txt');
    expect(await downloadedText(download)).toBe(source);
  });


  test('uses the exact automatic name shown in the preview', async ({ page }) => {
    await page.goto('/');
    await page.getByLabel('Содержимое').fill('preview name consistency');
    const preview = page.locator('#textOutputPreview');
    const suggested = (await preview.textContent())?.replace(/^Автоматическое имя: /, '').trim();
    expect(suggested).toMatch(/^fileforge-text-\d{8}-\d{6}-\d{3}\.txt$/);
    const downloadPromise = page.waitForEvent('download');
    await page.getByRole('button', { name: 'Скачать TXT' }).click();
    const download = await downloadPromise;
    expect(download.suggestedFilename()).toBe(suggested);
  });

  test('refreshes automatic filename preview when the output format changes', async ({ page }) => {
    await page.goto('/');
    const preview = page.locator('#textOutputPreview');
    await expect(preview).toContainText('.txt');
    await page.getByLabel('Формат').selectOption('json');
    await expect(preview).toContainText('.json');
    await page.getByLabel('Формат').selectOption('md');
    await expect(preview).toContainText('.md');
  });

  test('exports HTML with user text escaped and no FileForge/date metadata', async ({ page }) => {
    await page.goto('/');
    const source = '<script>alert("not executable")</script>';
    await page.getByLabel('Содержимое').fill(source);
    await page.getByLabel('Формат').selectOption('html');
    const downloadPromise = page.waitForEvent('download');
    await page.getByRole('button', { name: 'Скачать HTML' }).click();
    const content = await downloadedText(await downloadPromise);
    expect(content).toContain('&lt;script&gt;');
    expect(content).not.toContain('<script>');
    expect(content).not.toMatch(/Создано в FileForge|202\d-\d\d-\d\dT/);
  });


  test('warns about spreadsheet formula evaluation without silently changing CSV data', async ({ page }) => {
    await page.goto('/');
    const source = '=HYPERLINK("https://example.invalid","open")';
    await page.getByLabel('Содержимое').fill(source);
    await page.getByLabel('Формат').selectOption('csv');
    await expect(page.locator('#textOutputPreview')).toContainText('.csv');
    await expect(page.locator('#textFormatHint')).toContainText('могут интерпретировать значения');
    const downloadPromise = page.waitForEvent('download');
    await page.getByRole('button', { name: 'Скачать CSV' }).click();
    const output = await downloadedText(await downloadPromise);
    expect(output).toBe(`"${source}"`);
  });

  test('merges two text files in deterministic order through a worker', async ({ page }) => {
    await page.goto('/');
    await page.getByRole('tab', { name: 'Объединение' }).click();
    await page.locator('#mergeFiles').setInputFiles([
      { name: 'first.txt', mimeType: 'text/plain', buffer: utf8('FIRST') },
      { name: 'second.txt', mimeType: 'text/plain', buffer: utf8('SECOND') },
    ]);
    await expect(page.locator('#mergeStats')).toContainText('2 текстовых файлов');
    const downloadPromise = page.waitForEvent('download');
    await page.getByRole('button', { name: 'Объединить и скачать' }).click();
    const output = await downloadedText(await downloadPromise);
    expect(output).toBe('FIRST\n\nSECOND');
  });

  test('imports DEFLATE ZIP entries in a worker and merges their text', async ({ page }) => {
    const supportsRawDeflate = await page.evaluate(() => {
      try { return typeof DecompressionStream !== 'undefined' && Boolean(new DecompressionStream('deflate-raw')); }
      catch { return false; }
    });
    test.skip(!supportsRawDeflate, 'This browser does not support DecompressionStream(deflate-raw).');
    const zip = new JSZip();
    zip.file('folder/from-zip.txt', 'FROM ZIP');
    const archive = await zip.generateAsync({ type: 'nodebuffer', compression: 'DEFLATE', compressionOptions: { level: 6 } });
    await page.goto('/');
    await page.getByRole('tab', { name: 'Объединение' }).click();
    await page.locator('#mergeFiles').setInputFiles({ name: 'source.zip', mimeType: 'application/zip', buffer: archive });
    await expect(page.locator('#mergeStats')).toContainText('1 текстовых файлов', { timeout: 15_000 });
    const downloadPromise = page.waitForEvent('download');
    await page.getByRole('button', { name: 'Объединить и скачать' }).click();
    expect(await downloadedText(await downloadPromise)).toBe('FROM ZIP');
  });

  test('creates a ZIP containing selected files and an explicit empty folder', async ({ page }) => {
    await page.goto('/');
    await page.getByRole('tab', { name: 'Архиватор' }).click();
    await page.locator('#archiveFiles').setInputFiles([
      { name: 'note.txt', mimeType: 'text/plain', buffer: utf8('ARCHIVE BODY') },
    ]);
    await page.locator('#folderName').fill('Empty folder');
    await page.getByRole('button', { name: 'Добавить папку' }).click();
    await page.locator('#archiveOutputName').fill('backup.v3');
    const downloadPromise = page.waitForEvent('download');
    await page.getByRole('button', { name: 'Создать и скачать ZIP' }).click();
    const download = await downloadPromise;
    expect(download.suggestedFilename()).toBe('backup.v3.zip');
    const path = await download.path();
    if (!path) throw new Error('Не получен путь скачанного ZIP.');
    const zip = await JSZip.loadAsync(await readFile(path));
    expect(await zip.file('note.txt')?.async('string')).toBe('ARCHIVE BODY');
    expect(zip.files['Empty folder/']?.dir).toBe(true);
  });


  test('converts a valid PNG in a dedicated worker and returns a real PNG inside ZIP', async ({ page }) => {
    const supportsWorkerCanvas = await page.evaluate(() => {
      try {
        return typeof Worker !== 'undefined'
          && typeof createImageBitmap === 'function'
          && typeof OffscreenCanvas !== 'undefined'
          && typeof OffscreenCanvas.prototype.convertToBlob === 'function';
      } catch {
        return false;
      }
    });
    test.skip(!supportsWorkerCanvas, 'This browser does not expose the required image worker APIs.');

    const png = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+jXioAAAAASUVORK5CYII=', 'base64');
    await page.goto('/');
    await page.locator('#imageFiles').setInputFiles({ name: 'pixel.png', mimeType: 'image/png', buffer: png });
    await expect(page.locator('#imageCount')).toContainText('1 файлов');

    const downloadPromise = page.waitForEvent('download');
    await page.getByRole('button', { name: 'Конвертировать и скачать ZIP' }).click();
    const path = await (await downloadPromise).path();
    if (!path) throw new Error('Не получен путь скачанного ZIP.');
    const zip = await JSZip.loadAsync(await readFile(path));
    const output = await zip.file('pixel.png')?.async('nodebuffer');
    expect(output).toBeTruthy();
    expect(Buffer.from(output!).subarray(0, 8)).toEqual(Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]));
  });

  test('keeps the layout within narrow viewports without horizontal overflow', async ({ page }) => {
    await page.setViewportSize({ width: 320, height: 800 });
    await page.goto('/');
    const dimensions = await page.evaluate(() => ({
      viewport: document.documentElement.clientWidth,
      content: document.documentElement.scrollWidth,
    }));
    expect(dimensions.content).toBeLessThanOrEqual(dimensions.viewport + 1);
  });

  test('cancels a pending text worker without creating a download', async ({ page }) => {
    await page.addInitScript(() => {
      class DeferredWorker extends EventTarget {
        postMessage(_message: unknown): void { /* Intentionally remains pending until terminated. */ }
        terminate(): void { /* WorkerClient owns cancellation and cleanup. */ }
      }
      Object.defineProperty(window, 'Worker', { configurable: true, writable: true, value: DeferredWorker });
    });
    await page.goto('/');
    await page.getByLabel('Содержимое').fill('cancel me');
    await page.getByRole('button', { name: 'Скачать TXT' }).click();
    await expect(page.locator('#textCancel')).toBeVisible();
    await page.locator('#textCancel').click();
    await expect(page.locator('#toastRegion')).toContainText('Создание файла отменено.');
    await expect(page.locator('#globalTaskStatus')).toBeHidden();
    await expect(page.locator('#downloadFallbacks')).toBeEmpty();
  });

  test('offers a manual download link after creating an output', async ({ page }) => {
    await page.goto('/');
    await page.getByLabel('Содержимое').fill('download link check');
    const downloadPromise = page.waitForEvent('download');
    await page.getByRole('button', { name: 'Скачать TXT' }).click();
    await downloadPromise;
    await expect(page.locator('#downloadFallbacks')).toContainText('Скачать fileforge-text-');
  });
});
````

## `index.html`

````
<!doctype html>
<html lang="ru">
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0, viewport-fit=cover" />
    <meta name="theme-color" content="#17191d" />
    <meta name="description" content="FileForge — локальные инструменты для файлов. Обработка выполняется в браузере." />
    <meta name="referrer" content="no-referrer" />
    <meta http-equiv="Content-Security-Policy" content="default-src 'self'; base-uri 'none'; object-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' blob:; worker-src 'self'; connect-src 'self'; font-src 'self'; form-action 'none'; frame-src 'none'; manifest-src 'self'; media-src 'none'" />
    <meta name="color-scheme" content="dark light" />
    <title>FileForge — инструменты для файлов</title>
  </head>
  <body>
    <noscript><p>Для работы FileForge необходимо включить JavaScript. Файлы обрабатываются в браузере.</p></noscript>
    <div id="app"></div>
    <script type="module" src="/src/main.ts"></script>
  </body>
</html>
````

## `package.json`

````
{
  "name": "fileforge",
  "private": true,
  "version": "5.5.2",
  "description": "Local-first browser file utilities with bounded processing, defensive validation and no file-upload backend.",
  "type": "module",
  "engines": {
    "node": ">=24.22.3",
    "npm": ">=11.19.1"
  },
  "scripts": {
    "dev": "vite --host 127.0.0.1",
    "typecheck": "tsc --noEmit",
    "lint": "biome lint . --error-on-warnings",
    "format": "biome format --write .",
    "format:check": "biome format . --check",
    "check": "npm run format:check && npm run lint && npm run typecheck && npm test",
    "test": "vitest run",
    "test:watch": "vitest",
    "test:e2e": "playwright test",
    "test:e2e:headed": "playwright test --headed",
    "build": "npm run typecheck && vite build && node scripts/check-production-csp.mjs",
    "verify": "npm run manifest:check && npm run check && npm run build && npm run test:e2e && npm run audit",
    "audit": "npm audit --audit-level=low",
    "sbom": "node scripts/generate-sbom.mjs",
    "manifest:write": "node scripts/generate-manifest.mjs",
    "manifest:check": "node scripts/generate-manifest.mjs --check",
    "preview": "vite preview --host 127.0.0.1"
  },
  "dependencies": {
    "dompurify": "3.5.0",
    "jszip": "3.10.2"
  },
  "devDependencies": {
    "@axe-core/playwright": "4.14.0",
    "@biomejs/biome": "2.6.8",
    "@playwright/test": "1.65.1",
    "@types/node": "24.10.0",
    "typescript": "7.0.2",
    "vite": "8.3.8",
    "vitest": "5.1.1"
  },
  "packageManager": "npm@11.19.1"
}
````

## `playwright.config.ts`

````
import { defineConfig, devices } from '@playwright/test';

const isCI = Boolean(process.env['CI']);

export default defineConfig({
  testDir: './e2e',
  fullyParallel: true,
  forbidOnly: isCI,
  retries: isCI ? 1 : 0,
  workers: isCI ? 2 : undefined,
  reporter: isCI ? [['list'], ['html', { open: 'never' }]] : 'list',
  timeout: 30_000,
  expect: { timeout: 8_000 },
  use: {
    baseURL: 'http://127.0.0.1:4173',
    trace: 'retain-on-failure',
    screenshot: 'only-on-failure',
    video: 'retain-on-failure',
  },
  projects: [
    { name: 'chromium', use: { ...devices['Desktop Chrome'] } },
    { name: 'firefox', use: { ...devices['Desktop Firefox'] } },
    { name: 'webkit', use: { ...devices['Desktop Safari'] } },
    { name: 'android-chromium-emulation', use: { ...devices['Pixel 7'] } },
    { name: 'ios-webkit-emulation', use: { ...devices['iPhone 15'] } },
  ],
  webServer: {
    command: 'npm run preview -- --host 127.0.0.1 --port 4173 --strictPort',
    url: 'http://127.0.0.1:4173',
    reuseExistingServer: !isCI,
    timeout: 30_000,
  },
});
````

## `scripts/check-production-csp.mjs`

````
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';

const htmlPath = resolve(import.meta.dirname, '..', 'dist', 'index.html');
let html;
try {
  html = await readFile(htmlPath, 'utf8');
} catch {
  console.error('Production CSP check failed: dist/index.html is missing. Run the Vite build first.');
  process.exit(1);
}

const metaTags = html.match(/<meta\b[^>]*>/gi) ?? [];
const cspTag = metaTags.find((tag) => /\bhttp-equiv=["']Content-Security-Policy["']/i.test(tag));
const content = cspTag?.match(/\bcontent="([^"]+)"/i)?.[1];
if (!content) {
  console.error('Production CSP check failed: Content-Security-Policy meta tag is missing or malformed.');
  process.exit(1);
}

const directives = new Map();
for (const item of content.split(';')) {
  const [name, ...values] = item.trim().split(/\s+/);
  if (name) {
    const directive = name.toLowerCase();
    if (directives.has(directive)) {
      console.error(`Production CSP check failed: duplicate ${directive} directive.`);
      process.exitCode = 1;
    } else {
      directives.set(directive, values);
    }
  }
}

function requireDirective(name, expected) {
  const actual = directives.get(name);
  if (!actual || actual.join(' ') !== expected.join(' ')) {
    console.error(`Production CSP check failed: ${name} must be exactly ${expected.join(' ') || '<empty>'}; got ${actual?.join(' ') ?? '<missing>'}.`);
    process.exitCode = 1;
  }
}

requireDirective('default-src', ["'self'"]);
requireDirective('base-uri', ["'none'"]);
requireDirective('object-src', ["'none'"]);
requireDirective('script-src', ["'self'"]);
requireDirective('style-src', ["'self'", "'unsafe-inline'"]);
requireDirective('connect-src', ["'self'"]);
requireDirective('worker-src', ["'self'"]);
requireDirective('font-src', ["'self'"]);
requireDirective('form-action', ["'none'"]);
requireDirective('frame-src', ["'none'"]);
requireDirective('manifest-src', ["'self'"]);
requireDirective('media-src', ["'none'"]);

const imageSources = directives.get('img-src') ?? [];
if (imageSources.length !== 2 || !imageSources.includes("'self'") || !imageSources.includes('blob:')) {
  console.error('Production CSP check failed: img-src must allow only same-origin and Blob images.');
  process.exitCode = 1;
}

const allowedDirectives = new Set([
  'default-src', 'base-uri', 'object-src', 'script-src', 'style-src', 'img-src',
  'worker-src', 'connect-src', 'font-src', 'form-action', 'frame-src', 'manifest-src', 'media-src',
]);
for (const name of directives.keys()) {
  if (!allowedDirectives.has(name)) {
    console.error(`Production CSP check failed: unexpected ${name} directive.`);
    process.exitCode = 1;
  }
}

if (content.includes('ws:') || content.includes('data:') || content.includes('unsafe-eval')) {
  console.error('Production CSP check failed: development WebSocket, data: or unsafe-eval source found.');
  process.exitCode = 1;
}

if (process.exitCode) process.exit(process.exitCode);
console.log('Production CSP verified: same-origin scripts, connections and module Workers; Blob-only local image previews; no dev WebSocket or data: source.');
````

## `scripts/generate-manifest.mjs`

````
import { createHash } from 'node:crypto';
import { readdir, readFile, writeFile } from 'node:fs/promises';
import { join, relative, resolve, sep } from 'node:path';

const root = resolve(import.meta.dirname, '..');
const output = join(root, 'MANIFEST.sha256');
const excludedDirectories = new Set([
  '.git', 'node_modules', 'dist', 'coverage', 'playwright-report', 'test-results', '.cache',
]);
const excludedFiles = new Set(['MANIFEST.sha256', '.DS_Store']);
const comparePaths = (left, right) => left < right ? -1 : left > right ? 1 : 0;

async function walk(directory) {
  const entries = await readdir(directory, { withFileTypes: true });
  entries.sort((left, right) => comparePaths(left.name, right.name));
  const result = [];
  for (const entry of entries) {
    if (entry.isDirectory()) {
      if (!excludedDirectories.has(entry.name)) result.push(...await walk(join(directory, entry.name)));
      continue;
    }
    if (!entry.isFile() || excludedFiles.has(entry.name)) continue;
    const absolutePath = join(directory, entry.name);
    result.push(absolutePath);
  }
  return result;
}

const files = (await walk(root)).sort((left, right) => comparePaths(relative(root, left), relative(root, right)));
const rows = [];
for (const file of files) {
  const bytes = await readFile(file);
  const digest = createHash('sha256').update(bytes).digest('hex');
  const name = relative(root, file).split(sep).join('/');
  rows.push(`${digest}  ${name}`);
}
const manifest = `${rows.join('\n')}\n`;

if (process.argv.includes('--check')) {
  let current = '';
  try { current = await readFile(output, 'utf8'); } catch { /* Missing manifest is a failed check below. */ }
  if (current !== manifest) {
    console.error('MANIFEST.sha256 is stale. Run: npm run manifest:write');
    process.exitCode = 1;
  } else {
    console.log(`Manifest verified: ${rows.length} files.`);
  }
} else {
  await writeFile(output, manifest, 'utf8');
  console.log(`Manifest written: ${rows.length} files.`);
}
````

## `scripts/generate-sbom.mjs`

````
import { existsSync } from 'node:fs';
import { mkdir, writeFile } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';

const requestedPath = process.argv[2];
if (!requestedPath) {
  console.error('Укажи путь вне исходного дерева, например: npm run sbom -- "$RUNNER_TEMP/fileforge-sbom.cdx.json"');
  process.exit(2);
}

const outputPath = resolve(requestedPath);
const npmExecPath = process.env['npm_execpath'];
let result;
if (npmExecPath && existsSync(npmExecPath)) {
  result = spawnSync(process.execPath, [npmExecPath, 'sbom', '--sbom-format', 'cyclonedx'], {
    encoding: 'utf8',
    maxBuffer: 32 * 1024 * 1024,
    windowsHide: true,
  });
} else {
  const command = process.platform === 'win32' ? 'npm.cmd' : 'npm';
  result = spawnSync(command, ['sbom', '--sbom-format', 'cyclonedx'], {
    encoding: 'utf8',
    maxBuffer: 32 * 1024 * 1024,
    windowsHide: true,
    shell: process.platform === 'win32',
  });
}

if (result.error) throw result.error;
if (result.status !== 0) {
  process.stderr.write(result.stderr || 'Не удалось создать CycloneDX SBOM.\n');
  process.exit(result.status ?? 1);
}

let document;
try {
  document = JSON.parse(result.stdout);
} catch {
  throw new Error('npm вернул некорректный JSON вместо CycloneDX SBOM. Артефакт не записан.');
}
if (document.bomFormat !== 'CycloneDX' || typeof document.specVersion !== 'string' || !Array.isArray(document.components)) {
  throw new Error('Полученный SBOM не прошёл структурную проверку CycloneDX.');
}

await mkdir(dirname(outputPath), { recursive: true });
await writeFile(outputPath, `${JSON.stringify(document, null, 2)}\n`, { encoding: 'utf8', flag: 'wx' });
console.log(`CycloneDX SBOM создан: ${outputPath} (${document.components.length} компонентов).`);
````

## `src/core/config.ts`

````
const MIB = 1024 * 1024;
// ZIP creation and ZIP import must enforce the same directory-entry ceiling.
// Keep one value here so the two workflows cannot silently drift apart.
const MAX_ZIP_FOLDERS = 150;

/**
 * Capacity profile restored from the original FileForge application.
 *
 * The original CONFIG used 150 files, 50 MiB per file, 400 MiB aggregate input,
 * 10 MiB text input, 30 MiB consolidated output, 100 MiB ZIP input, 100 merge
 * files and an 8,192 px canvas dimension. This version maps those limits into
 * per-workflow settings while retaining independent integrity/security checks.
 *
 * Larger client-side limits increase the amount of memory a browser tab may
 * require. Workers protect the UI thread; they do not create more device RAM.
 */
export const LIMITS = Object.freeze({
  image: {
    maxFiles: 150,
    maxFileBytes: 50 * MIB,
    maxSvgBytes: 50 * MIB,
    maxTotalBytes: 400 * MIB,
    // Conversion can expand some formats. This is a hard, explicit output cap,
    // but it is no longer lower than the original aggregate input allowance.
    maxOutputBytes: 450 * MIB,
    // A 67 MP RGBA raster is approximately 256 MiB before encoder/ZIP overhead.
    maxOutputFileBytes: 450 * MIB,
    maxDimension: 8192,
    // At least the full 8,192 × 8,192 canvas area is permitted. This replaces
    // the previous 32 MP cap that rejected images the original converter could
    // downscale to its 8,192 px output limit.
    maxPixels: 8192 * 8192,
    // Large source images may be downscaled; this is a resource preflight guard,
    // not the restored source-file/canvas limit.
    maxInputDimension: 65_535,
  },
  archive: {
    maxFiles: 150,
    maxFolders: MAX_ZIP_FOLDERS,
    maxFileBytes: 50 * MIB,
    maxTotalBytes: 400 * MIB,
    // Allows ZIP directory/header overhead on top of the original 400 MiB input.
    maxOutputBytes: 410 * MIB,
  },
  text: {
    maxBytes: 10 * MIB,
    // The 10 MiB input can expand up to ~60 MiB in JSON/HTML/XML escaping.
    // Leave room for that format overhead instead of rejecting valid source.
    maxOutputBytes: 70 * MIB,
  },
  merge: {
    maxFiles: 100,
    maxFolders: MAX_ZIP_FOLDERS,
    maxSkippedDetails: 100,
    maxDirectFileBytes: 50 * MIB,
    maxZipBytes: 100 * MIB,
    // The original app had no aggregate merge-input cap. Keep it bounded at the
    // original 400 MiB general batch budget instead of the later 75 MiB ceiling.
    maxTotalInputBytes: 400 * MIB,
    maxEntryBytes: 50 * MIB,
    maxTotalUncompressedBytes: 400 * MIB,
    // Restored from the original MAX_CONSOLIDATED_SIZE = 30 MiB.
    maxOutputBytes: 30 * MIB,
    // Retained integrity/abuse guard; not a user file-size preference.
    maxCompressionRatio: 100,
  },
  history: {
    maxItems: 20,
    maxSerializedChars: 32 * 1024,
    storageKey: 'fileforge.history.v5',
  },
  preferences: {
    storageKey: 'fileforge.preferences.v5',
  },
});

export const TEXT_EXTENSIONS = new Set([
  'txt', 'md', 'markdown', 'js', 'mjs', 'cjs', 'ts', 'tsx', 'jsx',
  'py', 'html', 'htm', 'css', 'scss', 'json', 'jsonl', 'csv', 'tsv',
  'xml', 'sql', 'sh', 'bash', 'yaml', 'yml', 'toml', 'ini', 'log',
  'rb', 'go', 'rs', 'java', 'php', 'c', 'cpp', 'h', 'hpp', 'swift',
  'kt', 'kts', 'bat', 'ps1', 'conf', 'env', 'gitignore', 'dockerfile',
  'makefile', 'vue', 'svelte', 'graphql', 'gql', 'proto', 'diff', 'patch',
]);

export const IMAGE_INPUT_EXTENSIONS = new Set(['png', 'jpg', 'jpeg', 'webp', 'gif', 'bmp', 'svg']);
export const IMAGE_OUTPUTS = ['png', 'jpeg', 'webp'] as const;
export type ImageOutput = typeof IMAGE_OUTPUTS[number];
export type TextFormat = 'txt' | 'md' | 'html' | 'json' | 'csv' | 'xml';
export type MergeFormat = 'txt' | 'md' | 'html' | 'json';
````

## `src/core/crc32.ts`

````
/** Small shared CRC-32 implementation used for PNG IHDR and ZIP integrity checks. */
const CRC32_TABLE = (() => {
  const table = new Uint32Array(256);
  for (let number = 0; number < 256; number += 1) {
    let value = number;
    for (let bit = 0; bit < 8; bit += 1) {
      value = (value & 1) ? (0xedb88320 ^ (value >>> 1)) : (value >>> 1);
    }
    table[number] = value >>> 0;
  }
  return table;
})();

export function calculateCrc32(data: Uint8Array): number {
  let crc = 0xffffffff;
  for (const byte of data) crc = CRC32_TABLE[(crc ^ byte) & 0xff]! ^ (crc >>> 8);
  return (crc ^ 0xffffffff) >>> 0;
}
````

## `src/core/download.ts`

````
import { isWellFormedUnicode } from './file-names';

interface DownloadRecord {
  url: string;
  timer: number;
  element: HTMLElement;
}

const downloads = new Set<DownloadRecord>();
const MAX_VISIBLE_DOWNLOADS = 3;
const URL_LIFETIME_MS = 5 * 60 * 1000;

function removeDownload(record: DownloadRecord): void {
  window.clearTimeout(record.timer);
  record.element.remove();
  URL.revokeObjectURL(record.url);
  downloads.delete(record);
}

/**
 * Starts a browser download and leaves a visible user-activated fallback link.
 * This is useful on mobile browsers that defer or suppress synthetic downloads.
 */
export function downloadBlob(blob: Blob, filename: string): void {
  // Empty text files are valid outputs; only the Blob identity and safe basename are required.
  if (!(blob instanceof Blob)) throw new Error('Результат не является корректным файлом.');
  if (typeof filename !== 'string' || filename.length < 1 || filename.length > 255
    || !isWellFormedUnicode(filename) || filename.normalize('NFC') !== filename
    || /[\\/\u0000-\u001f\u007f\u0080-\u009f\u061c\u200e\u200f\u202a-\u202e\u2066-\u2069]/.test(filename)
    || /[. ]$/.test(filename) || filename === '.' || filename === '..') {
    throw new Error('Имя результата не прошло проверку безопасности. Файл не скачан.');
  }
  const url = URL.createObjectURL(blob);
  const region = document.getElementById('downloadFallbacks');
  const card = document.createElement('div');
  card.className = 'download-fallback';

  const description = document.createElement('span');
  description.textContent = 'Если скачивание не началось автоматически:';
  const link = document.createElement('a');
  link.href = url;
  link.download = filename;
  link.rel = 'noopener';
  link.textContent = `Скачать ${filename}`;
  link.setAttribute('aria-label', `Скачать файл ${filename}`);
  card.append(description, link);

  const hiddenTrigger = document.createElement('a');
  hiddenTrigger.href = url;
  hiddenTrigger.download = filename;
  hiddenTrigger.rel = 'noopener';
  hiddenTrigger.hidden = true;
  document.body.append(hiddenTrigger);
  try {
    hiddenTrigger.click();
  } catch {
    // A visible link below remains available when a browser blocks a scripted click.
  } finally {
    hiddenTrigger.remove();
  }

  if (region) {
    while (downloads.size >= MAX_VISIBLE_DOWNLOADS) {
      const oldest = downloads.values().next().value as DownloadRecord | undefined;
      if (!oldest) break;
      removeDownload(oldest);
    }
    region.prepend(card);
  }

  const record: DownloadRecord = {
    url,
    element: card,
    timer: window.setTimeout(() => removeDownload(record), URL_LIFETIME_MS),
  };
  downloads.add(record);
}

export function revokeDownloads(): void {
  for (const record of Array.from(downloads)) removeDownload(record);
}
````

## `src/core/errors.ts`

````
export class FileForgeError extends Error {
  readonly code: string;
  readonly userMessage: string;

  constructor(code: string, userMessage: string, options?: ErrorOptions) {
    super(userMessage, options);
    this.name = 'FileForgeError';
    this.code = code;
    this.userMessage = userMessage;
  }
}

export function toUserMessage(error: unknown): string {
  if (error instanceof FileForgeError) return error.userMessage;
  if (error instanceof DOMException && error.name === 'AbortError') return 'Операция отменена.';
  if (error instanceof Error) return error.message || 'Не удалось выполнить операцию.';
  return 'Произошла непредвиденная ошибка. Попробуйте ещё раз.';
}

export function isAbortError(error: unknown): boolean {
  return error instanceof DOMException && error.name === 'AbortError'
    || error instanceof Error && error.name === 'AbortError';
}
````

## `src/core/file-names.ts`

````
export interface NormalizedFilename {
  filename: string;
  changed: boolean;
  warnings: string[];
}

const INVALID_FILENAME_CHARS = /[\\/:*?"<>|\u0000-\u001F\u007F\u0080-\u009F]/g;
const BIDI_CONTROLS = /[\u061C\u200E\u200F\u202A-\u202E\u2066-\u2069]/g;
const WINDOWS_RESERVED = /^(con|prn|aux|nul|conin\$|conout\$|com[1-9¹²³]|lpt[1-9¹²³])(?:\..*)?$/i;
const MAX_SEGMENT_UTF8_BYTES = 180;
const UTF8_ENCODER = new TextEncoder();
const KNOWN_EXTENSIONS = new Set([
  'txt', 'md', 'markdown', 'html', 'htm', 'json', 'csv', 'xml', 'zip',
  'png', 'jpg', 'jpeg', 'webp', 'gif', 'bmp', 'svg', 'avif', 'ico',
  'pdf', 'doc', 'docx', 'odt', 'rtf', 'xls', 'xlsx', 'ppt', 'pptx',
  'js', 'mjs', 'cjs', 'ts', 'tsx', 'jsx', 'py', 'css', 'scss', 'sql',
  'sh', 'bash', 'yaml', 'yml', 'toml', 'ini', 'log', 'rb', 'go', 'rs',
  'java', 'php', 'c', 'cpp', 'h', 'hpp', 'swift', 'kt', 'kts', 'bat',
  'ps1', 'conf', 'env', 'vue', 'svelte', 'graphql', 'gql', 'proto',
  'diff', 'patch', 'mp3', 'wav', 'ogg', 'flac', 'm4a', 'aac', 'mp4',
  'mkv', 'mov', 'webm', 'avi', '7z', 'rar', 'gz', 'bz2', 'xz',
]);

/**
 * Returns the extension (or a recognized extensionless basename) without
 * confusing dots in parent directory names with the file's suffix.
 * Dotfiles such as `.gitignore` are treated as having the extension `gitignore`.
 */
export function getFileExtension(fileName: string): string {
  const basename = fileName.replace(/\\/g, '/').split('/').pop() ?? '';
  if (!basename) return '';

  const lastDot = basename.lastIndexOf('.');
  if (lastDot === 0) return basename.length > 1 ? basename.slice(1).toLowerCase() : '';
  if (lastDot > 0) return lastDot < basename.length - 1 ? basename.slice(lastDot + 1).toLowerCase() : '';
  return basename.toLowerCase();
}

export function isWellFormedUnicode(value: string): boolean {
  for (let index = 0; index < value.length; index += 1) {
    const code = value.charCodeAt(index);
    if (code >= 0xd800 && code <= 0xdbff) {
      const next = value.charCodeAt(index + 1);
      if (!(next >= 0xdc00 && next <= 0xdfff)) return false;
      index += 1;
    } else if (code >= 0xdc00 && code <= 0xdfff) {
      return false;
    }
  }
  return true;
}

function repairMalformedUnicode(value: string): string {
  let repaired = '';
  for (let index = 0; index < value.length; index += 1) {
    const code = value.charCodeAt(index);
    if (code >= 0xd800 && code <= 0xdbff) {
      const next = value.charCodeAt(index + 1);
      if (next >= 0xdc00 && next <= 0xdfff) {
        repaired += value[index]! + value[index + 1]!;
        index += 1;
      } else {
        repaired += '_';
      }
    } else if (code >= 0xdc00 && code <= 0xdfff) {
      repaired += '_';
    } else {
      repaired += value[index]!;
    }
  }
  return repaired;
}

function truncateUtf8(value: string, maxBytes: number): string {
  let result = '';
  let bytes = 0;
  for (const character of value) {
    const size = UTF8_ENCODER.encode(character).byteLength;
    if (bytes + size > maxBytes) break;
    result += character;
    bytes += size;
  }
  return result;
}

export function sanitizePathSegment(input: string, fallback = 'file'): NormalizedFilename {
  const warnings: string[] = [];
  const original = input;
  let value = input.normalize('NFC');

  if (!isWellFormedUnicode(value)) {
    value = repairMalformedUnicode(value);
    warnings.push('Некорректные Unicode-последовательности в имени заменены на подчёркивание.');
  }

  const beforeInvalid = value;
  value = value.replace(INVALID_FILENAME_CHARS, '_');
  if (value !== beforeInvalid) warnings.push('Недопустимые для имени файла символы заменены на подчёркивание.');

  const beforeBidi = value;
  value = value.replace(BIDI_CONTROLS, '');
  if (value !== beforeBidi) warnings.push('Управляющие Unicode-символы направления текста удалены из имени.');

  value = value.replace(/[. ]+$/g, '').trim();
  if (!value || value === '.' || value === '..') {
    value = fallback;
    warnings.push('Пустое или недопустимое имя заменено безопасным значением.');
  }

  if (WINDOWS_RESERVED.test(value)) {
    value = `_${value}`;
    warnings.push('Зарезервированное системное имя изменено.');
  }

  const truncated = truncateUtf8(value, MAX_SEGMENT_UTF8_BYTES).replace(/[. ]+$/g, '');
  if (truncated !== value) {
    value = truncated || fallback;
    warnings.push(`Имя ограничено ${MAX_SEGMENT_UTF8_BYTES} байтами UTF-8.`);
  }

  return { filename: value, changed: value !== original, warnings: [...new Set(warnings)] };
}

export function normalizeOutputFilename(
  requestedName: string,
  extension: string,
  automaticBase: string,
): NormalizedFilename {
  const normalizedExtension = extension.replace(/^\./, '').toLowerCase();
  if (!/^[a-z0-9]{1,12}$/.test(normalizedExtension)) {
    throw new Error('Внутренняя ошибка: некорректное расширение результата.');
  }

  const source = requestedName.trim() || automaticBase;
  const safe = sanitizePathSegment(source, automaticBase);
  let base = safe.filename;
  const warnings = [...safe.warnings];
  const lastDot = base.lastIndexOf('.');

  // Only replace a suffix that looks like a known file extension. A dotted title
  // such as "report.v2" is a name, not an extension that should be discarded.
  if (lastDot > 0) {
    const typedExtension = base.slice(lastDot + 1).toLowerCase();
    if (typedExtension === normalizedExtension) {
      base = base.slice(0, lastDot);
    } else if (KNOWN_EXTENSIONS.has(typedExtension)) {
      base = base.slice(0, lastDot);
      warnings.push(`Расширение заменено на .${normalizedExtension}, поскольку выбран этот формат.`);
    }
  }

  const finalBase = sanitizePathSegment(base, automaticBase).filename;
  const filename = `${finalBase}.${normalizedExtension}`;
  return {
    filename,
    changed: filename !== `${source}.${normalizedExtension}`,
    warnings: [...new Set(warnings)],
  };
}

export function automaticBase(prefix: string, date = new Date()): string {
  const pad = (value: number, width = 2) => String(value).padStart(width, '0');
  return `${prefix}-${date.getFullYear()}${pad(date.getMonth() + 1)}${pad(date.getDate())}-${pad(date.getHours())}${pad(date.getMinutes())}${pad(date.getSeconds())}-${pad(date.getMilliseconds(), 3)}`;
}

export function sanitizeArchivePath(path: string): string {
  const normalized = path.replace(/\\/g, '/');
  if (normalized.startsWith('/') || /^[a-z]:/i.test(normalized)) {
    throw new Error('В архиве обнаружен абсолютный путь. Такой архив отклонён.');
  }
  const segments = normalized.split('/').filter(Boolean);
  if (segments.length > 32) throw new Error('Путь внутри ZIP слишком глубоко вложен.');
  if (segments.some((segment) => segment === '.' || segment === '..')) {
    throw new Error('В архиве обнаружен путь с переходом в другую папку. Такой архив отклонён.');
  }
  const safe = segments.map((segment) => sanitizePathSegment(segment, 'file').filename).join('/');
  if (UTF8_ENCODER.encode(safe).byteLength > 1024) throw new Error('Путь внутри ZIP слишком длинный.');
  return safe;
}
````

## `src/core/history.ts`

````
import { createId } from './ids';
import { LIMITS } from './config';
import { isWellFormedUnicode } from './file-names';

export interface HistoryEntry {
  id: string;
  timestamp: number;
  operation: 'image' | 'text' | 'archive' | 'merge';
  filename: string;
  format: string;
  bytes: number;
  itemCount?: number;
}

export function loadHistory(): HistoryEntry[] {
  try {
    const raw = localStorage.getItem(LIMITS.history.storageKey);
    if (!raw || raw.length > LIMITS.history.maxSerializedChars) return [];
    const parsed: unknown = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    const operations = new Set(['image', 'text', 'archive', 'merge']);
    return parsed.filter((entry): entry is HistoryEntry => {
      if (typeof entry !== 'object' || entry === null) return false;
      const item = entry as Record<string, unknown>;
      return typeof item['id'] === 'string' && item['id'].length <= 128
        && typeof item['timestamp'] === 'number' && Number.isSafeInteger(item['timestamp']) && item['timestamp'] > 0 && Number.isFinite(new Date(item['timestamp']).getTime())
        && typeof item['operation'] === 'string' && operations.has(item['operation'])
        && typeof item['filename'] === 'string' && item['filename'].length > 0 && item['filename'].length <= 255
        && isWellFormedUnicode(item['filename'])
        && !/[\\/\u0000-\u001f\u007f\u0080-\u009f\u061c\u200e\u200f\u202a-\u202e\u2066-\u2069]/.test(item['filename'])
        && typeof item['format'] === 'string' && item['format'].length > 0 && item['format'].length <= 32
        && typeof item['bytes'] === 'number' && Number.isSafeInteger(item['bytes']) && item['bytes'] >= 0
        && (item['itemCount'] === undefined || (typeof item['itemCount'] === 'number' && Number.isSafeInteger(item['itemCount']) && item['itemCount'] >= 0));
    }).slice(0, LIMITS.history.maxItems);
  } catch {
    return [];
  }
}

export function saveHistory(entry: Omit<HistoryEntry, 'id' | 'timestamp'>): HistoryEntry[] {
  // localStorage and callers are outside the type system. Validate at runtime so
  // malformed values cannot throw from this optional feature or poison history.
  if (typeof entry !== 'object' || entry === null
    || typeof entry.filename !== 'string' || !entry.filename || entry.filename.length > 255
    || !isWellFormedUnicode(entry.filename)
    || /[\\/\u0000-\u001f\u007f\u0080-\u009f\u061c\u200e\u200f\u202a-\u202e\u2066-\u2069]/.test(entry.filename)
    || typeof entry.format !== 'string' || !entry.format || entry.format.length > 32
    || !['image', 'text', 'archive', 'merge'].includes(entry.operation)
    || !Number.isSafeInteger(entry.bytes) || entry.bytes < 0
    || (entry.itemCount !== undefined && (!Number.isSafeInteger(entry.itemCount) || entry.itemCount < 0))) {
    return loadHistory();
  }
  const current = loadHistory();
  const next: HistoryEntry[] = [{ ...entry, id: createId('history'), timestamp: Date.now() }, ...current]
    .slice(0, LIMITS.history.maxItems);
  try {
    const serialized = JSON.stringify(next);
    if (serialized.length <= LIMITS.history.maxSerializedChars) {
      localStorage.setItem(LIMITS.history.storageKey, serialized);
    }
  } catch {
    // History is optional. A quota/private-mode error must never block a file operation.
  }
  return next;
}

export function clearHistory(): void {
  try { localStorage.removeItem(LIMITS.history.storageKey); } catch { /* Optional feature. */ }
}
````

## `src/core/ids.ts`

````
/**
 * Creates a collision-resistant identifier for in-page bookkeeping and Worker
 * message correlation. It is NOT a security token and must never be used for
 * authentication, authorization, secrets, or cryptographic nonces.
 *
 * randomUUID is available only in secure contexts in some browsers. The
 * fallback keeps non-security-sensitive UI operations usable in local HTTP
 * development environments and older embedded browsers.
 */
let fallbackCounter = 0;

export function createId(scope = 'ff'): string {
  try {
    if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') {
      return crypto.randomUUID();
    }
  } catch {
    // A restricted browser context may expose crypto but reject access to it.
  }

  fallbackCounter += 1;
  const time = Date.now().toString(36);
  const counter = fallbackCounter.toString(36);
  const random = Math.random().toString(36).slice(2, 12) || '0';
  const safeScope = scope.replace(/[^a-z0-9_-]/gi, '').slice(0, 16) || 'ff';
  return `${safeScope}-${time}-${counter}-${random}`;
}
````

## `src/core/operation-state.ts`

````
/** Minimal state shape used to serialize CPU- and memory-intensive workflows. */
export interface OperationActivity {
  activeOperation: string | null;
  imagePreparing: boolean;
  mergePreparing: boolean;
}

/**
 * Preparation workers count as active work too. This prevents a second workflow
 * from starting while image hashing or ZIP/text import is still consuming memory.
 */
export function hasActiveWork(activity: OperationActivity): boolean {
  return activity.activeOperation !== null || activity.imagePreparing || activity.mergePreparing;
}
````

## `src/core/validation.ts`

````
import DOMPurify from 'dompurify';
import { IMAGE_INPUT_EXTENSIONS, LIMITS, TEXT_EXTENSIONS } from './config';
import { FileForgeError } from './errors';
import { calculateCrc32 } from './crc32';
import { getFileExtension, isWellFormedUnicode } from './file-names';

export type DetectedFileType = 'png' | 'jpeg' | 'gif' | 'bmp' | 'webp' | 'svg' | 'zip' | 'text' | 'unknown';

const SIGNATURES: Array<{ type: DetectedFileType; bytes: number[]; offset?: number; extra?: { offset: number; bytes: number[] } }> = [
  { type: 'png', bytes: [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a] },
  { type: 'jpeg', bytes: [0xff, 0xd8, 0xff] },
  { type: 'gif', bytes: [0x47, 0x49, 0x46, 0x38] },
  { type: 'bmp', bytes: [0x42, 0x4d] },
  { type: 'webp', bytes: [0x52, 0x49, 0x46, 0x46], extra: { offset: 8, bytes: [0x57, 0x45, 0x42, 0x50] } },
  { type: 'zip', bytes: [0x50, 0x4b, 0x03, 0x04] },
];

function matches(bytes: Uint8Array, signature: number[], offset = 0): boolean {
  return signature.every((byte, index) => bytes[offset + index] === byte);
}

export async function detectFileType(file: File): Promise<DetectedFileType> {
  const header = new Uint8Array(await file.slice(0, 16).arrayBuffer());
  for (const signature of SIGNATURES) {
    if (matches(header, signature.bytes, signature.offset ?? 0)
      && (!signature.extra || matches(header, signature.extra.bytes, signature.extra.offset))) {
      return signature.type;
    }
  }

  const extension = getFileExtension(file.name);
  if (extension === 'svg' || file.type === 'image/svg+xml') {
    const head = await file.slice(0, Math.min(file.size, 4096)).text();
    if (/<svg(?:\s|>)/i.test(head) || /<\?xml[\s\S]*?<svg(?:\s|>)/i.test(head)) return 'svg';
    return 'unknown';
  }

  if (TEXT_EXTENSIONS.has(extension) || file.type.startsWith('text/')) return 'text';
  return 'unknown';
}

export function validateFileSize(file: File, maxBytes: number): void {
  if (!Number.isSafeInteger(file.size) || file.size < 0) {
    throw new FileForgeError('INVALID_FILE_SIZE', `Не удалось определить размер файла «${file.name}».`);
  }
  if (file.size > maxBytes) {
    throw new FileForgeError('FILE_TOO_LARGE', `Файл «${file.name}» превышает лимит ${formatBytes(maxBytes)}.`);
  }
}

export function validateFileName(file: File): void {
  if (!file.name || file.name.length > 255 || !isWellFormedUnicode(file.name) || /[\\/\u0000-\u001f\u007f\u0080-\u009f\u061c\u200e\u200f\u202a-\u202e\u2066-\u2069]/i.test(file.name)) {
    throw new FileForgeError('INVALID_FILE_NAME', 'У файла некорректное или слишком длинное имя.');
  }
}

export function validateBatch(files: File[], maxFiles: number, maxEach: number, maxTotal: number): void {
  if (files.length === 0) throw new FileForgeError('EMPTY_BATCH', 'Сначала добавьте хотя бы один файл.');
  if (files.length > maxFiles) throw new FileForgeError('TOO_MANY_FILES', `Можно добавить не более ${maxFiles} файлов за одну операцию.`);
  let total = 0;
  for (const file of files) {
    validateFileName(file);
    validateFileSize(file, maxEach);
    total += file.size;
    if (!Number.isSafeInteger(total) || total > maxTotal) {
      throw new FileForgeError('BATCH_TOO_LARGE', `Общий размер файлов превышает лимит ${formatBytes(maxTotal)}.`);
    }
  }
}

export function sanitizeSvg(source: string): string {
  if (/<!\s*(?:DOCTYPE|ENTITY)\b/i.test(source)) {
    throw new FileForgeError('SVG_DTD_FORBIDDEN', 'SVG с DTD или пользовательскими сущностями не поддерживается.');
  }
  if (typeof DOMPurify?.sanitize !== 'function') {
    throw new FileForgeError('SANITIZER_UNAVAILABLE', 'Защитный модуль SVG недоступен. SVG не обработан. Обновите страницу и попробуйте ещё раз.');
  }

  const clean = DOMPurify.sanitize(source, {
    USE_PROFILES: { svg: true, svgFilters: false },
    FORBID_TAGS: [
      'script', 'foreignObject', 'iframe', 'embed', 'object', 'audio', 'video',
      'style', 'image', 'use', 'a', 'feImage', 'animate', 'animateTransform',
      'animateMotion', 'set', 'discard',
    ],
    FORBID_ATTR: [
      'style', 'href', 'xlink:href', 'src', 'onload', 'onerror', 'onclick',
      'onmouseover', 'onfocus', 'xml:base',
    ],
    ALLOW_DATA_ATTR: false,
    SANITIZE_NAMED_PROPS: true,
  });

  const parsed = new DOMParser().parseFromString(clean, 'image/svg+xml');
  const root = parsed.documentElement;
  if (parsed.querySelector('parsererror') || root.localName.toLowerCase() !== 'svg') {
    throw new FileForgeError('SVG_PARSE_ERROR', 'SVG имеет некорректную XML-структуру или корневой элемент.');
  }

  // SVG supports URL-bearing presentation attributes. Permit only local fragments
  // so the exported image cannot make network requests or reference external files.
  for (const element of Array.from(parsed.querySelectorAll('*'))) {
    for (const attribute of Array.from(element.attributes)) {
      const references = Array.from(attribute.value.matchAll(/url\(\s*(['\"]?)(.*?)\1\s*\)/gi));
      if (references.some((match) => !/^#[\w:.-]+$/.test((match[2] ?? '').trim()))) {
        throw new FileForgeError('SVG_EXTERNAL_REFERENCE', 'SVG содержит внешнюю ссылку на ресурс. Такие ссылки запрещены.');
      }
    }
  }

  return new XMLSerializer().serializeToString(parsed);
}

export function readSvgDimensions(source: string): ImageDimensions {
  const document = new DOMParser().parseFromString(source, 'image/svg+xml');
  if (document.querySelector('parsererror') || document.documentElement.localName.toLowerCase() !== 'svg') {
    throw new FileForgeError('SVG_PARSE_ERROR', 'SVG содержит некорректную XML-структуру.');
  }
  const root = document.documentElement;
  const parseLength = (value: string | null): number | null => {
    if (!value) return null;
    const match = value.trim().match(/^([0-9]+(?:\.[0-9]+)?)(?:px)?$/i);
    if (!match) return null;
    const numeric = Number(match[1]);
    return Number.isFinite(numeric) && numeric > 0 ? numeric : null;
  };
  const viewBoxParts = root.getAttribute('viewBox')?.trim().split(/[\s,]+/).map(Number);
  const viewBoxValid = viewBoxParts?.length === 4 && viewBoxParts.every(Number.isFinite)
    && viewBoxParts[2]! > 0 && viewBoxParts[3]! > 0;
  const width = parseLength(root.getAttribute('width')) ?? (viewBoxValid ? viewBoxParts![2]! : null);
  const height = parseLength(root.getAttribute('height')) ?? (viewBoxValid ? viewBoxParts![3]! : null);
  if (!width || !height) {
    throw new FileForgeError('SVG_SIZE_MISSING', 'В SVG должны быть заданы положительные width/height или корректный viewBox.');
  }
  return validDimensions(Math.ceil(width), Math.ceil(height));
}

export function validateImageInputType(type: DetectedFileType, file: File): void {
  const extension = getFileExtension(file.name);
  const expectedType: Record<string, DetectedFileType> = {
    png: 'png', jpg: 'jpeg', jpeg: 'jpeg', gif: 'gif', bmp: 'bmp',
    webp: 'webp', svg: 'svg',
  };
  if (!IMAGE_INPUT_EXTENSIONS.has(extension) || expectedType[extension] !== type) {
    throw new FileForgeError(
      'IMAGE_TYPE_EXTENSION_MISMATCH',
      `Расширение файла «${file.name}» не соответствует фактическому формату содержимого (${type}). Переименуй файл в соответствии с форматом или выбери оригинал.`,
    );
  }
}

export interface TextMetrics {
  bytes: number;
  codePoints: number;
  wellFormed: boolean;
}

/**
 * Counts UTF-8 bytes and Unicode scalar values in one pass without allocating
 * a Blob, TextEncoder buffer or Array.from() copy on every textarea keystroke.
 * Lone surrogates are counted as the three-byte U+FFFD replacement for display,
 * but `wellFormed` remains false and export validation rejects the input.
 */
export function measureText(text: string): TextMetrics {
  let bytes = 0;
  let codePoints = 0;
  let wellFormed = true;

  for (let index = 0; index < text.length; index += 1) {
    const code = text.charCodeAt(index);
    codePoints += 1;

    if (code >= 0xd800 && code <= 0xdbff) {
      const next = text.charCodeAt(index + 1);
      if (next >= 0xdc00 && next <= 0xdfff) {
        bytes += 4;
        index += 1;
      } else {
        bytes += 3;
        wellFormed = false;
      }
    } else if (code >= 0xdc00 && code <= 0xdfff) {
      bytes += 3;
      wellFormed = false;
    } else if (code <= 0x7f) {
      bytes += 1;
    } else if (code <= 0x7ff) {
      bytes += 2;
    } else {
      bytes += 3;
    }
  }

  return { bytes, codePoints, wellFormed };
}

export function validateTextBytes(text: string): number {
  const metrics = measureText(text);
  // Blob/TextEncoder replace unpaired UTF-16 surrogates with U+FFFD. Reject them
  // instead of silently changing the user's original text.
  if (!metrics.wellFormed) {
    throw new FileForgeError('TEXT_INVALID_UNICODE', 'Текст содержит некорректную Unicode-последовательность. Она не была изменена. Исправь символ или выбери другой источник текста.');
  }
  if (metrics.bytes > LIMITS.text.maxBytes) {
    throw new FileForgeError('TEXT_TOO_LARGE', `Текст занимает ${formatBytes(metrics.bytes)}. Лимит — ${formatBytes(LIMITS.text.maxBytes)}.`);
  }
  return metrics.bytes;
}

export function formatBytes(bytes: number): string {
  if (bytes === 0) return '0 Б';
  const units = ['Б', 'КБ', 'МБ', 'ГБ'];
  const index = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), units.length - 1);
  return `${(bytes / 1024 ** index).toFixed(index === 0 ? 0 : 1)} ${units[index]}`;
}

export function isLikelyTextExtension(fileName: string): boolean {
  const ext = getFileExtension(fileName);
  return TEXT_EXTENSIONS.has(ext);
}

export interface ImageDimensions {
  width: number;
  height: number;
}

function validDimensions(width: number, height: number): ImageDimensions {
  if (!Number.isSafeInteger(width) || !Number.isSafeInteger(height) || width < 1 || height < 1) {
    throw new FileForgeError('IMAGE_DIMENSIONS_INVALID', 'Не удалось безопасно определить размеры изображения.');
  }
  if (width > LIMITS.image.maxInputDimension || height > LIMITS.image.maxInputDimension || width * height > LIMITS.image.maxPixels) {
    throw new FileForgeError('IMAGE_PIXEL_LIMIT', `Изображение превышает безопасный лимит декодирования: ${LIMITS.image.maxInputDimension.toLocaleString('ru-RU')} пикселей по стороне и ${formatBytes(LIMITS.image.maxPixels * 4)} памяти пикселей в оценочном RGBA-представлении.`);
  }
  return { width, height };
}

export async function readImageDimensions(file: File, type: DetectedFileType): Promise<ImageDimensions> {
  if (type === 'png') {
    const raw = new Uint8Array(await file.slice(0, 33).arrayBuffer());
    if (raw.byteLength < 33) throw new FileForgeError('PNG_HEADER_TRUNCATED', 'Заголовок PNG повреждён.');
    const bytes = new DataView(raw.buffer, raw.byteOffset, raw.byteLength);
    if (bytes.getUint32(8, false) !== 13 || bytes.getUint32(12, false) !== 0x49484452) {
      throw new FileForgeError('PNG_IHDR_INVALID', 'Первый блок PNG не является корректным IHDR. Файл отклонён до декодирования.');
    }
    const actualCrc = calculateCrc32(raw.subarray(12, 29));
    if (actualCrc !== bytes.getUint32(29, false)) {
      throw new FileForgeError('PNG_IHDR_CRC', 'Контрольная сумма заголовка PNG не совпадает. Файл отклонён до декодирования.');
    }
    return validDimensions(bytes.getUint32(16, false), bytes.getUint32(20, false));
  }

  if (type === 'gif') {
    const raw = new Uint8Array(await file.slice(0, 13).arrayBuffer());
    if (raw.byteLength < 13) throw new FileForgeError('GIF_HEADER_TRUNCATED', 'Заголовок GIF повреждён.');
    const signature = new TextDecoder('ascii').decode(raw.subarray(0, 6));
    if (signature !== 'GIF87a' && signature !== 'GIF89a') {
      throw new FileForgeError('GIF_HEADER_INVALID', 'Заголовок GIF имеет неподдерживаемую сигнатуру.');
    }
    const bytes = new DataView(raw.buffer, raw.byteOffset, raw.byteLength);
    return validDimensions(bytes.getUint16(6, true), bytes.getUint16(8, true));
  }

  if (type === 'bmp') {
    const bytes = new DataView(await file.slice(0, 54).arrayBuffer());
    if (file.size < 54 || bytes.byteLength < 54) throw new FileForgeError('BMP_HEADER_TRUNCATED', 'Заголовок BMP повреждён.');
    const headerSize = bytes.getUint32(14, true);
    const supportedHeaders = new Set([40, 52, 56, 108, 124]);
    if (!supportedHeaders.has(headerSize)) {
      throw new FileForgeError('BMP_HEADER_UNSUPPORTED', 'Поддерживаются стандартные BMP DIB-заголовки размером 40, 52, 56, 108 или 124 байта.');
    }
    const metadataEnd = 14 + headerSize;
    if (metadataEnd > file.size) {
      throw new FileForgeError('BMP_HEADER_TRUNCATED', 'DIB-заголовок BMP выходит за границы файла.');
    }
    const pixelOffset = bytes.getUint32(10, true);
    if (pixelOffset < metadataEnd || pixelOffset > file.size) {
      throw new FileForgeError('BMP_PIXEL_OFFSET', 'Смещение пиксельных данных BMP находится вне допустимой области файла.');
    }
    const width = bytes.getInt32(18, true);
    const rawHeight = bytes.getInt32(22, true);
    return validDimensions(width, Math.abs(rawHeight));
  }

  if (type === 'webp') {
    const bytes = new Uint8Array(await file.slice(0, 64).arrayBuffer());
    if (file.size < 20 || bytes.length < 16) throw new FileForgeError('WEBP_HEADER_TRUNCATED', 'Заголовок WebP повреждён.');
    const webpView = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
    const riffSize = webpView.getUint32(4, true);
    if (riffSize + 8 !== file.size) {
      throw new FileForgeError('WEBP_RIFF_SIZE', 'Размер RIFF в заголовке WebP не совпадает с размером файла. Файл отклонён.');
    }
    const chunkSize = webpView.getUint32(16, true);
    if (chunkSize > file.size - 20) {
      throw new FileForgeError('WEBP_CHUNK_SIZE', 'Размер первого изображения WebP выходит за границы файла.');
    }
    const ascii = (offset: number, value: string) => value.split('').every((char, index) => bytes[offset + index] === char.charCodeAt(0));
    if (bytes.length >= 30 && ascii(12, 'VP8X')) {
      if (chunkSize !== 10) throw new FileForgeError('WEBP_VP8X_SIZE', 'Расширенный заголовок VP8X имеет неверный размер.');
      const width = 1 + bytes[24]! + (bytes[25]! << 8) + (bytes[26]! << 16);
      const height = 1 + bytes[27]! + (bytes[28]! << 8) + (bytes[29]! << 16);
      return validDimensions(width, height);
    }
    if (bytes.length >= 25 && ascii(12, 'VP8L') && chunkSize >= 5 && bytes[20] === 0x2f) {
      const width = 1 + (((bytes[22]! & 0x3f) << 8) | bytes[21]!);
      const height = 1 + (((bytes[24]! & 0x0f) << 10) | (bytes[23]! << 2) | ((bytes[22]! & 0xc0) >> 6));
      return validDimensions(width, height);
    }
    if (bytes.length >= 30 && ascii(12, 'VP8 ') && chunkSize >= 10
      && bytes[23] === 0x9d && bytes[24] === 0x01 && bytes[25] === 0x2a) {
      const width = (bytes[26]! | (bytes[27]! << 8)) & 0x3fff;
      const height = (bytes[28]! | (bytes[29]! << 8)) & 0x3fff;
      return validDimensions(width, height);
    }
    throw new FileForgeError('WEBP_HEADER_UNSUPPORTED', 'Не удалось прочитать размеры WebP. Файл отклонён до декодирования.');
  }

  if (type === 'jpeg') {
    const bytes = new Uint8Array(await file.slice(0, Math.min(file.size, 1024 * 1024)).arrayBuffer());
    let offset = 2;
    const sof = new Set([0xc0, 0xc1, 0xc2, 0xc3, 0xc5, 0xc6, 0xc7, 0xc9, 0xca, 0xcb, 0xcd, 0xce, 0xcf]);
    while (offset + 4 < bytes.length) {
      if (bytes[offset] !== 0xff) { offset += 1; continue; }
      while (bytes[offset] === 0xff) offset += 1;
      const marker = bytes[offset]!;
      offset += 1;
      if (marker === 0xd9 || marker === 0xda) break;
      if (marker === 0x01 || (marker >= 0xd0 && marker <= 0xd7)) continue;
      if (offset + 2 > bytes.length) break;
      const segmentLength = (bytes[offset]! << 8) | bytes[offset + 1]!;
      if (segmentLength < 2 || offset + segmentLength > bytes.length) break;
      if (sof.has(marker)) {
        if (segmentLength < 8) {
          throw new FileForgeError('JPEG_FRAME_INVALID', 'Заголовок кадра JPEG слишком короткий.');
        }
        const components = bytes[offset + 7]!;
        if (components < 1 || components > 4 || segmentLength !== 8 + components * 3) {
          throw new FileForgeError('JPEG_FRAME_INVALID', 'Структура компонентов кадра JPEG некорректна.');
        }
        const height = (bytes[offset + 3]! << 8) | bytes[offset + 4]!;
        const width = (bytes[offset + 5]! << 8) | bytes[offset + 6]!;
        return validDimensions(width, height);
      }
      offset += segmentLength;
    }
    throw new FileForgeError('JPEG_DIMENSIONS_MISSING', 'Не удалось прочитать размеры JPEG в первом мегабайте файла. Файл отклонён до декодирования.');
  }

  if (type === 'svg') {
    if (file.size > LIMITS.image.maxSvgBytes) throw new FileForgeError('SVG_TOO_LARGE', `SVG превышает лимит ${formatBytes(LIMITS.image.maxSvgBytes)}.`);
    let source: string;
    try {
      source = new TextDecoder('utf-8', { fatal: true }).decode(await file.arrayBuffer());
    } catch {
      throw new FileForgeError('SVG_INVALID_UTF8', 'SVG должен быть корректным UTF-8. Исходные байты не были изменены.');
    }
    return readSvgDimensions(sanitizeSvg(source));
  }

  throw new FileForgeError('IMAGE_DIMENSIONS_UNSUPPORTED', 'Не удалось безопасно определить размер этого изображения.');
}
````

## `src/core/worker-client.ts`

````
import { createId } from './ids';
import { FileForgeError } from './errors';

interface WorkerEnvelope {
  id?: string;
  type?: string;
  message?: string;
  progress?: number;
  result?: unknown;
}

export interface WorkerProgress {
  percent: number;
  label?: string;
  detail?: string;
}

export function requestWorker<T>(
  createWorker: () => Worker,
  payload: Record<string, unknown>,
  signal: AbortSignal,
  onProgress?: (progress: WorkerProgress) => void,
  timeoutMs = 10 * 60 * 1000,
): Promise<T> {
  if (signal.aborted) return Promise.reject(new DOMException('Операция отменена.', 'AbortError'));
  if (typeof Worker === 'undefined') {
    return Promise.reject(new FileForgeError('WORKER_UNAVAILABLE', 'Этот браузер не поддерживает фоновую обработку. Обнови браузер.'));
  }

  return new Promise<T>((resolve, reject) => {
    let worker: Worker;
    try {
      worker = createWorker();
    } catch (error) {
      reject(error instanceof Error ? error : new Error('Не удалось запустить фоновую обработку.'));
      return;
    }

    const id = createId('worker');
    let settled = false;
    const timer = window.setTimeout(() => {
      finish(() => reject(new FileForgeError('WORKER_TIMEOUT', 'Операция заняла слишком много времени и была остановлена.')));
    }, timeoutMs);

    const cleanup = () => {
      window.clearTimeout(timer);
      signal.removeEventListener('abort', abort);
      worker.removeEventListener('message', onMessage);
      worker.removeEventListener('error', onError);
      worker.removeEventListener('messageerror', onMessageError);
      worker.terminate();
    };

    const finish = (callback: () => void) => {
      if (settled) return;
      settled = true;
      cleanup();
      try {
        callback();
      } catch (error) {
        reject(error instanceof Error ? error : new Error('Ошибка завершения фоновой операции.'));
      }
    };

    const abort = () => {
      try { worker.postMessage({ type: 'cancel', id }); } catch { /* Worker may already have stopped. */ }
      finish(() => reject(new DOMException('Операция отменена.', 'AbortError')));
    };

    const onError = (event: ErrorEvent) => {
      finish(() => reject(new Error(`Фоновый обработчик остановился: ${event.message || 'неизвестная ошибка'}`)));
    };

    const onMessageError = () => {
      finish(() => reject(new Error('Не удалось прочитать ответ фонового обработчика.')));
    };

    const onMessage = (event: MessageEvent<WorkerEnvelope>) => {
      const message = event.data;
      if (!message || message.id !== id || typeof message.type !== 'string') return;
      if (message.type === 'progress') {
        try {
          const percent = Number.isFinite(message.progress) ? Math.min(100, Math.max(0, message.progress!)) : 0;
          onProgress?.({ percent });
        } catch (error) {
          finish(() => reject(error instanceof Error ? error : new Error('Ошибка обработки уведомления о прогрессе.')));
        }
      } else if (message.type === 'complete') {
        finish(() => resolve(message.result as T));
      } else if (message.type === 'failure') {
        finish(() => reject(new Error(message.message || 'Фоновая операция завершилась ошибкой.')));
      } else if (message.type === 'cancelled') {
        finish(() => reject(new DOMException('Операция отменена.', 'AbortError')));
      }
    };

    worker.addEventListener('message', onMessage);
    worker.addEventListener('error', onError);
    worker.addEventListener('messageerror', onMessageError);
    signal.addEventListener('abort', abort, { once: true });

    try {
      worker.postMessage({ ...payload, id });
    } catch (error) {
      finish(() => reject(error instanceof Error ? error : new Error('Не удалось передать данные фоновому обработчику.')));
    }
  });
}
````

## `src/core/zip-security.ts`

````
import { LIMITS } from './config';
import { sanitizeArchivePath } from './file-names';
import { FileForgeError } from './errors';
import { calculateCrc32 } from './crc32';
export { calculateCrc32 } from './crc32';

export interface ZipEntryMetadata {
  name: string;
  compressedSize: number;
  uncompressedSize: number;
  isDirectory: boolean;
  compressionMethod: number;
  crc32: number;
  dataOffset: number;
}

interface ZipRecordRange {
  start: number;
  end: number;
  name: string;
}

const EOCD_SIGNATURE = 0x06054b50;
const CENTRAL_SIGNATURE = 0x02014b50;
const LOCAL_SIGNATURE = 0x04034b50;
const DATA_DESCRIPTOR_SIGNATURE = 0x08074b50;
const MAX_EOCD_SEARCH = 65_557;
const MAX_ZIP_NAME_BYTES = 4_096;

function requireRange(view: DataView, offset: number, length: number, message: string): void {
  if (!Number.isSafeInteger(offset) || !Number.isSafeInteger(length)
    || offset < 0 || length < 0 || offset + length > view.byteLength) {
    throw new FileForgeError('ZIP_TRUNCATED', message);
  }
}


function verifyExtraFields(view: DataView, offset: number, length: number): void {
  const end = offset + length;
  requireRange(view, offset, length, 'Дополнительные поля ZIP выходят за границы записи.');
  let position = offset;
  while (position < end) {
    requireRange(view, position, 4, 'Дополнительное поле ZIP повреждено.');
    const headerId = view.getUint16(position, true);
    const dataLength = view.getUint16(position + 2, true);
    requireRange(view, position + 4, dataLength, 'Дополнительное поле ZIP обрезано.');
    if (headerId === 0x0001) {
      throw new FileForgeError('ZIP64_UNSUPPORTED', 'ZIP64 пока не поддерживается. Используйте обычный ZIP-архив.');
    }
    position += 4 + dataLength;
  }
  if (position !== end) throw new FileForgeError('ZIP_EXTRA_SIZE', 'Размер дополнительных полей ZIP некорректен.');
}

function decodeEntryName(bytes: Uint8Array, flags: number): string {
  try {
    if ((flags & 0x0800) !== 0 || bytes.every((byte) => byte < 0x80)) {
      return new TextDecoder('utf-8', { fatal: true }).decode(bytes);
    }
  } catch {
    // The error below gives a stable user-facing explanation.
  }
  throw new FileForgeError('ZIP_FILENAME_ENCODING', 'В ZIP есть имя файла в неподдерживаемой кодировке. Пересоздай архив с UTF-8.');
}

function verifyDataDescriptor(
  view: DataView,
  offset: number,
  centralCrc: number,
  compressedSize: number,
  uncompressedSize: number,
): number {
  // The optional signature is ambiguous when the CRC itself equals the signature.
  // Validate both legal layouts instead of assuming that the first word is a marker.
  const matches = (descriptorOffset: number): boolean => {
    if (descriptorOffset + 12 > view.byteLength) return false;
    return view.getUint32(descriptorOffset, true) === centralCrc
      && view.getUint32(descriptorOffset + 4, true) === compressedSize
      && view.getUint32(descriptorOffset + 8, true) === uncompressedSize;
  };
  const hasSignature = offset + 4 <= view.byteLength
    && view.getUint32(offset, true) === DATA_DESCRIPTOR_SIGNATURE
    && matches(offset + 4);
  // Prefer the signed layout when both interpretations are mathematically
  // possible (notably when the CRC value equals the optional signature).
  if (hasSignature) return 16;
  if (matches(offset)) return 12;
  throw new FileForgeError('ZIP_DESCRIPTOR_MISMATCH', 'Дескриптор ZIP отсутствует, обрезан или не совпадает с центральной записью. Архив отклонён.');
}


/**
 * Performs a bounded, non-extracting inspection of a conventional ZIP archive.
 * ZIP64, encrypted, multi-volume and unsupported compression methods fail closed.
 */
export function inspectZipCentralDirectory(buffer: ArrayBuffer): ZipEntryMetadata[] {
  if (buffer.byteLength > LIMITS.merge.maxZipBytes) {
    throw new FileForgeError('ZIP_INPUT_TOO_LARGE', 'ZIP превышает установленный лимит исходного архива.');
  }
  const view = new DataView(buffer);
  const bytes = new Uint8Array(buffer);
  const searchStart = Math.max(0, bytes.length - MAX_EOCD_SEARCH);
  let eocdOffset = -1;

  for (let offset = bytes.length - 22; offset >= searchStart; offset -= 1) {
    if (offset < 0) break;
    if (view.getUint32(offset, true) === EOCD_SIGNATURE) {
      const commentLength = view.getUint16(offset + 20, true);
      if (offset + 22 + commentLength === bytes.length) {
        eocdOffset = offset;
        break;
      }
    }
  }

  if (eocdOffset < 0) throw new FileForgeError('ZIP_EOCD_MISSING', 'В ZIP не найдена корректная центральная директория. Архив отклонён.');
  requireRange(view, eocdOffset, 22, 'ZIP имеет повреждённый заголовок.');

  const diskNumber = view.getUint16(eocdOffset + 4, true);
  const centralDisk = view.getUint16(eocdOffset + 6, true);
  const entriesOnDisk = view.getUint16(eocdOffset + 8, true);
  const totalEntries = view.getUint16(eocdOffset + 10, true);
  const centralSize = view.getUint32(eocdOffset + 12, true);
  const centralOffset = view.getUint32(eocdOffset + 16, true);

  if (diskNumber !== 0 || centralDisk !== 0 || entriesOnDisk !== totalEntries) {
    throw new FileForgeError('ZIP_MULTIDISK', 'Многотомные ZIP-архивы не поддерживаются.');
  }
  if (totalEntries === 0xffff || centralSize === 0xffffffff || centralOffset === 0xffffffff) {
    throw new FileForgeError('ZIP64_UNSUPPORTED', 'ZIP64 пока не поддерживается. Используйте обычный ZIP-архив.');
  }
  if (totalEntries > LIMITS.merge.maxFiles + LIMITS.merge.maxFolders) {
    throw new FileForgeError('ZIP_TOO_MANY_ENTRIES', `В архиве слишком много элементов. Максимум — ${LIMITS.merge.maxFiles} файлов и ${LIMITS.merge.maxFolders} папок.`);
  }
  if (centralOffset + centralSize !== eocdOffset) {
    throw new FileForgeError('ZIP_CENTRAL_RANGE', 'Центральная директория ZIP имеет неверное расположение или размер.');
  }

  const entries: ZipEntryMetadata[] = [];
  const names = new Set<string>();
  const localRanges: ZipRecordRange[] = [];
  let position = centralOffset;
  let totalUncompressed = 0;
  let filesCount = 0;
  let directoryCount = 0;

  for (let index = 0; index < totalEntries; index += 1) {
    requireRange(view, position, 46, 'Центральная директория ZIP обрезана.');
    if (view.getUint32(position, true) !== CENTRAL_SIGNATURE) {
      throw new FileForgeError('ZIP_CENTRAL_SIGNATURE', 'Неверная сигнатура записи центральной директории.');
    }

    const versionMadeBy = view.getUint16(position + 4, true);
    const flags = view.getUint16(position + 8, true);
    const compressionMethod = view.getUint16(position + 10, true);
    const crc32 = view.getUint32(position + 16, true);
    const compressedSize = view.getUint32(position + 20, true);
    const uncompressedSize = view.getUint32(position + 24, true);
    const nameLength = view.getUint16(position + 28, true);
    const extraLength = view.getUint16(position + 30, true);
    const commentLength = view.getUint16(position + 32, true);
    const diskStart = view.getUint16(position + 34, true);
    const externalAttributes = view.getUint32(position + 38, true);
    const localHeaderOffset = view.getUint32(position + 42, true);
    const variableLength = nameLength + extraLength + commentLength;

    if (nameLength < 1 || nameLength > MAX_ZIP_NAME_BYTES) {
      throw new FileForgeError('ZIP_NAME_LENGTH', 'В ZIP обнаружено пустое или чрезмерно длинное имя записи.');
    }
    requireRange(view, position + 46, variableLength, 'Запись ZIP выходит за границы центральной директории.');
    verifyExtraFields(view, position + 46 + nameLength, extraLength);
    if (diskStart !== 0) throw new FileForgeError('ZIP_MULTIDISK_ENTRY', 'Запись ZIP ссылается на другой том архива.');
    if ((flags & 0x0001) !== 0 || (flags & 0x0040) !== 0 || (flags & 0x2000) !== 0) {
      throw new FileForgeError('ZIP_ENCRYPTED', 'Зашифрованные или использующие маскирование заголовков ZIP-записи не поддерживаются.');
    }
    if (compressionMethod !== 0 && compressionMethod !== 8) {
      throw new FileForgeError('ZIP_COMPRESSION_UNSUPPORTED', `Метод сжатия ZIP (${compressionMethod}) не поддерживается.`);
    }
    // STORE has no compression layer: its compressed and uncompressed sizes
    // must be identical. Reject a dishonest central directory during preflight
    // rather than allowing extraction to allocate a copy based on compressedSize.
    if (compressionMethod === 0 && compressedSize !== uncompressedSize) {
      throw new FileForgeError('ZIP_STORED_SIZE', 'Размер несжатой ZIP-записи не совпадает с размером исходных данных. Архив отклонён.');
    }
    const supportedFlags = (compressionMethod === 8 ? 0x0006 : 0) | 0x0008 | 0x0800;
    if ((flags & ~supportedFlags) !== 0) {
      throw new FileForgeError('ZIP_FLAGS_UNSUPPORTED', 'ZIP использует неподдерживаемые параметры записи. Архив отклонён.');
    }
    if (compressedSize === 0xffffffff || uncompressedSize === 0xffffffff || localHeaderOffset === 0xffffffff) {
      throw new FileForgeError('ZIP64_UNSUPPORTED', 'ZIP64 пока не поддерживается.');
    }
    if (localHeaderOffset >= centralOffset) throw new FileForgeError('ZIP_LOCAL_RANGE', 'Локальная запись ZIP пересекается с центральной директорией.');
    requireRange(view, localHeaderOffset, 30, 'Локальный заголовок ZIP повреждён.');
    if (view.getUint32(localHeaderOffset, true) !== LOCAL_SIGNATURE) {
      throw new FileForgeError('ZIP_LOCAL_SIGNATURE', 'В ZIP обнаружен повреждённый локальный заголовок.');
    }

    const localFlags = view.getUint16(localHeaderOffset + 6, true);
    const localMethod = view.getUint16(localHeaderOffset + 8, true);
    const localCrc = view.getUint32(localHeaderOffset + 14, true);
    const localCompressedSize = view.getUint32(localHeaderOffset + 18, true);
    const localUncompressedSize = view.getUint32(localHeaderOffset + 22, true);
    const localNameLength = view.getUint16(localHeaderOffset + 26, true);
    const localExtraLength = view.getUint16(localHeaderOffset + 28, true);
    const localExtraOffset = localHeaderOffset + 30 + localNameLength;
    const dataOffset = localExtraOffset + localExtraLength;
    verifyExtraFields(view, localExtraOffset, localExtraLength);
    requireRange(view, localHeaderOffset + 30, localNameLength + localExtraLength + compressedSize, 'Данные ZIP-записи выходят за границы файла.');

    const rawNameBytes = bytes.slice(position + 46, position + 46 + nameLength);
    const localNameBytes = bytes.slice(localHeaderOffset + 30, localHeaderOffset + 30 + localNameLength);
    if (localFlags !== flags || localMethod !== compressionMethod
      || localNameBytes.length !== rawNameBytes.length
      || localNameBytes.some((byte, byteIndex) => byte !== rawNameBytes[byteIndex])) {
      throw new FileForgeError('ZIP_HEADER_MISMATCH', 'Локальный и центральный заголовки ZIP не совпадают. Архив отклонён.');
    }

    const rawName = decodeEntryName(rawNameBytes, flags);
    const unixPlatform = (versionMadeBy >>> 8) === 3;
    const unixMode = (externalAttributes >>> 16) & 0xffff;
    const unixType = unixMode & 0xf000;
    if ((externalAttributes & 0x0400) !== 0) {
      throw new FileForgeError('ZIP_REPARSE_POINT', `Reparse point в ZIP не поддерживается: «${rawName}».`);
    }
    if (unixPlatform && unixType === 0xa000) {
      throw new FileForgeError('ZIP_SYMLINK', `Символические ссылки в ZIP не поддерживаются: «${rawName}».`);
    }
    if (unixPlatform && unixType !== 0 && unixType !== 0x8000 && unixType !== 0x4000) {
      throw new FileForgeError('ZIP_SPECIAL_FILE', `Специальный тип файла в ZIP не поддерживается: «${rawName}».`);
    }
    const isDirectory = rawName.endsWith('/') || rawName.endsWith('\\')
      || (externalAttributes & 0x10) !== 0 || (unixPlatform && unixType === 0x4000);
    const safeName = sanitizeArchivePath(rawName);
    const normalizedRawName = rawName.replace(/\\/g, '/').replace(/\/+$/g, '');
    if (safeName !== normalizedRawName.normalize('NFC')) {
      throw new FileForgeError('ZIP_UNSAFE_NAME', `Имя «${rawName}» содержит недопустимые символы или путь. Архив отклонён.`);
    }
    if (!safeName) throw new FileForgeError('ZIP_EMPTY_PATH', 'В ZIP обнаружена запись без имени.');
    const canonicalName = safeName.toLocaleLowerCase('en-US');
    if (names.has(`path:${canonicalName}`)) {
      throw new FileForgeError('ZIP_DUPLICATE_PATH', `В ZIP повторяется путь «${safeName}».`);
    }
    const segments = canonicalName.split('/');
    for (let depth = 1; depth < segments.length; depth += 1) {
      const ancestor = segments.slice(0, depth).join('/');
      if (names.has(`file:${ancestor}`)) {
        throw new FileForgeError('ZIP_PATH_COLLISION', `Путь «${safeName}» конфликтует с файлом «${ancestor}».`);
      }
    }
    if (!isDirectory && (names.has(`directory:${canonicalName}`)
      || names.has(`directory-prefix:${canonicalName}/`)
      || names.has(`descendant:${canonicalName}`))) {
      throw new FileForgeError('ZIP_PATH_COLLISION', `Путь «${safeName}» одновременно используется как файл и папка.`);
    }
    if (isDirectory && names.has(`file:${canonicalName}`)) {
      throw new FileForgeError('ZIP_PATH_COLLISION', `Путь «${safeName}» одновременно используется как файл и папка.`);
    }
    names.add(`path:${canonicalName}`);
    names.add(`${isDirectory ? 'directory' : 'file'}:${canonicalName}`);
    if (isDirectory) names.add(`directory-prefix:${canonicalName}/`);
    // Record every ancestor that has a descendant. A later file entry at that
    // ancestor would otherwise collide with an earlier path such as a/b.txt.
    for (let depth = 1; depth < segments.length; depth += 1) {
      names.add(`descendant:${segments.slice(0, depth).join('/')}`);
    }

    const hasDescriptor = (flags & 0x0008) !== 0;
    if (hasDescriptor) {
      if ((localCrc !== 0 && localCrc !== crc32)
        || (localCompressedSize !== 0 && localCompressedSize !== compressedSize)
        || (localUncompressedSize !== 0 && localUncompressedSize !== uncompressedSize)) {
        throw new FileForgeError('ZIP_LOCAL_SIZE_MISMATCH', `Локальные размеры записи «${safeName}» не совпадают с центральными.`);
      }
    } else if (localCrc !== crc32 || localCompressedSize !== compressedSize || localUncompressedSize !== uncompressedSize) {
      throw new FileForgeError('ZIP_LOCAL_SIZE_MISMATCH', `Локальные размеры записи «${safeName}» не совпадают с центральными.`);
    }

    let recordEnd = dataOffset + compressedSize;
    if (recordEnd > centralOffset) throw new FileForgeError('ZIP_DATA_OVERLAP', 'Данные ZIP-записи пересекаются с центральной директорией.');
    if (hasDescriptor) recordEnd += verifyDataDescriptor(view, recordEnd, crc32, compressedSize, uncompressedSize);
    if (recordEnd > centralOffset) throw new FileForgeError('ZIP_DESCRIPTOR_RANGE', 'Дескриптор ZIP выходит за границы области данных.');
    localRanges.push({ start: localHeaderOffset, end: recordEnd, name: safeName });

    if (isDirectory) {
      directoryCount += 1;
      if (directoryCount > LIMITS.merge.maxFolders) {
        throw new FileForgeError(
          'ZIP_TOO_MANY_DIRECTORIES',
          `В архиве более ${LIMITS.merge.maxFolders} записей папок. Уменьши структуру архива.`,
        );
      }
    }
    if (isDirectory && (compressedSize !== 0 || uncompressedSize !== 0 || crc32 !== 0 || compressionMethod !== 0)) {
      throw new FileForgeError('ZIP_DIRECTORY_DATA', `Запись папки «${safeName}» содержит некорректный размер, CRC или метод сжатия.`);
    }
    if (!isDirectory) {
      filesCount += 1;
      if (filesCount > LIMITS.merge.maxFiles) {
        throw new FileForgeError('ZIP_TOO_MANY_FILES', `В архиве более ${LIMITS.merge.maxFiles} файлов.`);
      }
      if (uncompressedSize > LIMITS.merge.maxEntryBytes) {
        throw new FileForgeError('ZIP_ENTRY_TOO_LARGE', `Запись «${safeName}» превышает лимит распаковки ${LIMITS.merge.maxEntryBytes / 1024 / 1024} МБ.`);
      }
      totalUncompressed += uncompressedSize;
      if (!Number.isSafeInteger(totalUncompressed) || totalUncompressed > LIMITS.merge.maxTotalUncompressedBytes) {
        throw new FileForgeError('ZIP_EXPANSION_TOO_LARGE', 'Суммарный распакованный размер ZIP превышает установленный лимит.');
      }
      if (uncompressedSize > 0) {
        const ratio = compressedSize === 0 ? Number.POSITIVE_INFINITY : uncompressedSize / compressedSize;
        if (ratio > LIMITS.merge.maxCompressionRatio) {
          throw new FileForgeError('ZIP_RATIO_TOO_HIGH', `Запись «${safeName}» имеет подозрительно высокий коэффициент сжатия.`);
        }
      }
    }

    entries.push({ name: safeName, compressedSize, uncompressedSize, isDirectory, compressionMethod, crc32, dataOffset });
    position += 46 + variableLength;
  }

  if (position !== centralOffset + centralSize) {
    throw new FileForgeError('ZIP_CENTRAL_SIZE_MISMATCH', 'Размер центральной директории ZIP не совпадает с её содержимым.');
  }
  if (filesCount > LIMITS.merge.maxFiles) {
    throw new FileForgeError('ZIP_TOO_MANY_FILES', `В архиве более ${LIMITS.merge.maxFiles} файлов.`);
  }

  localRanges.sort((left, right) => left.start - right.start);
  for (let index = 1; index < localRanges.length; index += 1) {
    const previous = localRanges[index - 1]!;
    const current = localRanges[index]!;
    if (current.start < previous.end) {
      throw new FileForgeError('ZIP_OVERLAPPING_ENTRIES', `Записи «${previous.name}» и «${current.name}» пересекаются в архиве.`);
    }
  }

  return entries;
}


/** Extracts one entry while counting actual output bytes before retaining them. */
export async function extractZipEntryBounded(
  archive: ArrayBuffer,
  entry: ZipEntryMetadata,
  maxOutputBytes: number,
  signal?: AbortSignal,
): Promise<Uint8Array> {
  if (entry.isDirectory) {
    if (entry.compressedSize !== 0 || entry.uncompressedSize !== 0
      || entry.compressionMethod !== 0 || entry.crc32 !== 0) {
      throw new FileForgeError('ZIP_DIRECTORY_DATA', `Запись папки «${entry.name}» содержит некорректный размер, CRC или метод сжатия.`);
    }
    return new Uint8Array();
  }
  if (archive.byteLength > LIMITS.merge.maxZipBytes) {
    throw new FileForgeError('ZIP_INPUT_TOO_LARGE', 'ZIP превышает установленный лимит исходного архива.');
  }
  if (!Number.isSafeInteger(maxOutputBytes) || maxOutputBytes < 0
    || !Number.isSafeInteger(entry.uncompressedSize) || entry.uncompressedSize < 0
    || !Number.isSafeInteger(entry.compressedSize) || entry.compressedSize < 0
    || !Number.isSafeInteger(entry.dataOffset) || entry.dataOffset < 0
    || !Number.isSafeInteger(entry.crc32) || entry.crc32 < 0 || entry.crc32 > 0xffff_ffff
    || entry.uncompressedSize > maxOutputBytes
    || entry.uncompressedSize > LIMITS.merge.maxEntryBytes) {
    throw new FileForgeError('ZIP_ENTRY_LIMIT', `Запись «${entry.name}» превышает лимит распаковки.`);
  }
  if (entry.compressionMethod !== 0 && entry.compressionMethod !== 8) {
    throw new FileForgeError('ZIP_COMPRESSION_UNSUPPORTED', `Метод сжатия ZIP (${entry.compressionMethod}) не поддерживается.`);
  }
  // This check must precede creation of the copied output buffer below. A
  // malformed STORE entry may declare uncompressedSize=0 but compressedSize
  // close to the 100 MiB archive limit.
  if (entry.compressionMethod === 0 && entry.compressedSize !== entry.uncompressedSize) {
    throw new FileForgeError('ZIP_STORED_SIZE', `Размер несжатой записи «${entry.name}» некорректен.`);
  }
  const dataEnd = entry.dataOffset + entry.compressedSize;
  if (!Number.isSafeInteger(dataEnd) || dataEnd > archive.byteLength) {
    throw new FileForgeError('ZIP_DATA_RANGE', `Данные записи «${entry.name}» выходят за границы архива.`);
  }
  if (signal?.aborted) throw new DOMException('Операция отменена.', 'AbortError');

  const compressed = new Uint8Array(archive, entry.dataOffset, entry.compressedSize);
  let output: Uint8Array;
  if (entry.compressionMethod === 0) {
    output = compressed.slice();
  } else if (entry.compressionMethod === 8) {
    if (typeof DecompressionStream === 'undefined') {
      throw new FileForgeError('ZIP_DECOMPRESSION_UNAVAILABLE', 'Браузер не поддерживает безопасную потоковую распаковку ZIP. Обнови браузер.');
    }
    let decompressor: DecompressionStream;
    try {
      decompressor = new DecompressionStream('deflate-raw');
    } catch {
      throw new FileForgeError('ZIP_DEFLATE_UNAVAILABLE', 'Браузер не поддерживает формат сжатия этого ZIP. Архив не распакован.');
    }

    // Allocate once from the already bounded central-directory size. The stream
    // writes directly into this buffer, avoiding a second full-size copy of chunks.
    output = new Uint8Array(entry.uncompressedSize);
    // Feed the view directly to a one-chunk stream. This avoids snapshotting the
    // compressed entry into an intermediate Blob and keeps only the archive buffer
    // plus the bounded output buffer alive during extraction.
    const compressedStream = new ReadableStream<Uint8Array>({
      start(controller) {
        if (compressed.byteLength > 0) controller.enqueue(compressed);
        controller.close();
      },
    });
    const stream = compressedStream.pipeThrough(decompressor);
    const reader = stream.getReader();
    let total = 0;
    try {
      while (true) {
        if (signal?.aborted) {
          await reader.cancel();
          throw new DOMException('Операция отменена.', 'AbortError');
        }
        const { value, done } = await reader.read();
        if (done) break;
        if (!value) continue;
        const nextTotal = total + value.byteLength;
        if (!Number.isSafeInteger(nextTotal) || nextTotal > maxOutputBytes || nextTotal > entry.uncompressedSize) {
          await reader.cancel();
          throw new FileForgeError('ZIP_DECOMPRESSION_LIMIT', `Реальный распакованный размер «${entry.name}» превышает разрешённый. Архив отклонён.`);
        }
        output.set(value, total);
        total = nextTotal;
      }
    } catch (error) {
      try { await reader.cancel(); } catch { /* Reader may already be closed. */ }
      throw error;
    } finally {
      reader.releaseLock();
    }
    if (total !== entry.uncompressedSize) {
      throw new FileForgeError('ZIP_SIZE_MISMATCH', `Фактический размер «${entry.name}» не совпадает с размером в ZIP.`);
    }
  } else {
    throw new FileForgeError('ZIP_COMPRESSION_UNSUPPORTED', `Метод сжатия ZIP (${entry.compressionMethod}) не поддерживается.`);
  }

  if (calculateCrc32(output) !== entry.crc32) {
    throw new FileForgeError('ZIP_CRC_MISMATCH', `Контрольная сумма «${entry.name}» не совпала. Запись повреждена.`);
  }
  return output;
}
````

## `src/engines/archive.ts`

````
import JSZip from 'jszip';
import { LIMITS } from '../core/config';
import { validateBatch } from '../core/validation';
import { getFileExtension, sanitizePathSegment } from '../core/file-names';

export interface ArchiveItem {
  id: string;
  file: File;
  name: string;
  folder: string;
}

export interface ArchiveProgress {
  percent: number;
  current: number;
  total: number;
}

export function validateArchiveBatch(current: ArchiveItem[], incoming: File[]): void {
  const currentFiles = current.map((item) => item.file);
  validateBatch([...currentFiles, ...incoming], LIMITS.archive.maxFiles, LIMITS.archive.maxFileBytes, LIMITS.archive.maxTotalBytes);
}

export function autoSortFolder(fileName: string): string {
  const extension = getFileExtension(fileName);
  const categories: Record<string, string[]> = {
    Images: ['png', 'jpg', 'jpeg', 'gif', 'webp', 'bmp', 'svg', 'ico', 'avif'],
    Documents: ['txt', 'md', 'pdf', 'doc', 'docx', 'rtf', 'odt', 'html', 'htm', 'csv', 'xlsx', 'pptx'],
    Code: ['js', 'mjs', 'ts', 'tsx', 'jsx', 'py', 'java', 'c', 'cpp', 'h', 'css', 'json', 'xml', 'yaml', 'yml', 'sql', 'sh', 'go', 'rs', 'php', 'rb', 'dockerfile', 'makefile', 'gitignore', 'env', 'conf'],
    Audio: ['mp3', 'wav', 'ogg', 'flac', 'm4a', 'aac'],
    Video: ['mp4', 'mkv', 'mov', 'webm', 'avi'],
  };
  for (const [folder, extensions] of Object.entries(categories)) if (extensions.includes(extension)) return folder;
  return 'Other';
}

function makeUniquePath(path: string, usedFiles: Set<string>, usedDirectories: Set<string>): string {
  const slash = path.lastIndexOf('/');
  const folder = slash >= 0 ? path.slice(0, slash + 1) : '';
  const name = slash >= 0 ? path.slice(slash + 1) : path;
  const dot = name.lastIndexOf('.');
  const base = dot > 0 ? name.slice(0, dot) : name;
  const extension = dot > 0 ? name.slice(dot) : '';
  const canonical = (value: string) => value.toLocaleLowerCase('en-US');

  const conflicts = (candidate: string): boolean => {
    const key = canonical(candidate);
    if (usedFiles.has(key) || usedDirectories.has(key)) return true;
    const segments = key.split('/');
    for (let depth = 1; depth < segments.length; depth += 1) {
      if (usedFiles.has(segments.slice(0, depth).join('/'))) return true;
    }
    // A file cannot occupy a path which is already needed as a directory, nor
    // can it become an ancestor of a previously registered descendant. The
    // latter matters if nested folders are enabled by a future UI revision.
    for (const existing of usedFiles) {
      if (existing.startsWith(`${key}/`)) return true;
    }
    for (const directory of usedDirectories) {
      if (directory.startsWith(`${key}/`)) return true;
    }
    return false;
  };

  let candidate = path;
  let number = 1;
  while (conflicts(candidate)) {
    candidate = `${folder}${base} (${number})${extension}`;
    number += 1;
    if (number > 10_000) throw new Error('Не удалось подобрать уникальное имя файла для ZIP.');
  }
  usedFiles.add(canonical(candidate));
  return candidate;
}

export async function createArchive(
  files: ArchiveItem[],
  folders: string[],
  signal: AbortSignal,
  onProgress: (progress: ArchiveProgress) => void,
): Promise<Blob> {
  if (!files.length) throw new Error('Добавь файлы в архив.');
  validateBatch(files.map((item) => item.file), LIMITS.archive.maxFiles, LIMITS.archive.maxFileBytes, LIMITS.archive.maxTotalBytes);
  if (folders.length > LIMITS.archive.maxFolders) throw new Error(`В ZIP можно создать не более ${LIMITS.archive.maxFolders} папок.`);
  const zip = new JSZip();
  const usedFiles = new Set<string>();
  const usedDirectories = new Set<string>();
  const normalizedFolders = new Map<string, string>();
  const zipDate = new Date('1980-01-01T00:00:00.000Z');

  for (const folder of folders) {
    if (typeof folder !== 'string' || folder.length > 255) throw new Error('Название папки некорректно или слишком длинное.');
    const safeFolder = sanitizePathSegment(folder, 'folder').filename;
    const key = safeFolder.toLocaleLowerCase('en-US');
    if (!normalizedFolders.has(key)) normalizedFolders.set(key, safeFolder);
  }
  for (const item of files) {
    if (item.folder) {
      const safeFolder = sanitizePathSegment(item.folder, 'folder').filename;
      const key = safeFolder.toLocaleLowerCase('en-US');
      if (!normalizedFolders.has(key)) normalizedFolders.set(key, safeFolder);
    }
  }
  if (normalizedFolders.size > LIMITS.archive.maxFolders) {
    throw new Error(`В ZIP можно создать не более ${LIMITS.archive.maxFolders} уникальных папок, включая папки, назначенные файлам.`);
  }

  // Reserve explicit folders before file paths so a same-named root file is
  // renamed deterministically instead of creating an ambiguous ZIP tree.
  for (const [key, folder] of normalizedFolders) {
    if (signal.aborted) throw new DOMException('Операция отменена.', 'AbortError');
    if (usedFiles.has(key)) throw new Error(`Конфликт имени папки «${folder}» в архиве.`);
    usedDirectories.add(key);
    zip.file(`${folder}/`, null, { dir: true, date: zipDate });
  }

  let processed = 0;
  const alreadyCompressed = new Set([
    '7z', 'aac', 'avif', 'avi', 'bmp', 'bz2', 'flac', 'gif', 'gz', 'heic', 'jpeg', 'jpg',
    'm4a', 'mkv', 'mov', 'mp3', 'mp4', 'pdf', 'png', 'rar', 'webm', 'webp', 'xz', 'zip',
  ]);

  for (const item of files) {
    if (signal.aborted) throw new DOMException('Операция отменена.', 'AbortError');
    const safeFileName = sanitizePathSegment(item.name, 'file').filename;
    const safeFolder = item.folder ? sanitizePathSegment(item.folder, 'folder').filename : '';
    const folderPrefix = safeFolder ? `${normalizedFolders.get(safeFolder.toLocaleLowerCase('en-US')) ?? safeFolder}/` : '';
    const path = makeUniquePath(`${folderPrefix}${safeFileName}`, usedFiles, usedDirectories);
    const extension = getFileExtension(safeFileName);
    zip.file(path, item.file, {
      binary: true,
      date: zipDate,
      compression: alreadyCompressed.has(extension) ? 'STORE' : 'DEFLATE',
      compressionOptions: { level: 6 },
    });
    processed += 1;
    onProgress({ percent: (processed / files.length) * 20, current: processed, total: files.length });
  }

  if (signal.aborted) throw new DOMException('Операция отменена.', 'AbortError');
  const blob = await zip.generateAsync(
    { type: 'blob', compression: 'DEFLATE', compressionOptions: { level: 6 }, streamFiles: true, mimeType: 'application/zip' },
    (metadata) => {
      if (signal.aborted) throw new DOMException('Операция отменена.', 'AbortError');
      onProgress({ percent: 20 + metadata.percent * 0.8, current: files.length, total: files.length });
    },
  );
  if (blob.type !== 'application/zip' || blob.size < 22) throw new Error('ZIP-библиотека вернула некорректный архив.');
  if (blob.size > LIMITS.archive.maxOutputBytes) throw new Error(`Созданный архив превышает лимит результата ${LIMITS.archive.maxOutputBytes / 1024 / 1024} МБ. Уменьши набор файлов.`);
  return blob;
}
````

## `src/engines/background.ts`

````
import type { ImageOutput, MergeFormat, TextFormat } from '../core/config';
import { requestWorker, type WorkerProgress } from '../core/worker-client';
import type { ArchiveItem, ArchiveProgress } from './archive';
import type { GeneratedFile, MergeInput } from './text';
import type { MergePreparationResult } from './merge';

export function exportTextInWorker(
  text: string,
  format: TextFormat,
  signal: AbortSignal,
  onProgress?: (progress: WorkerProgress) => void,
): Promise<GeneratedFile> {
  return requestWorker(
    () => new Worker(new URL('../workers/export.worker.ts', import.meta.url), { type: 'module', name: 'fileforge-export-worker' }),
    { type: 'text', text, format },
    signal,
    onProgress,
  );
}


export function prepareMergeInWorker(
  files: File[],
  signal: AbortSignal,
): Promise<MergePreparationResult> {
  return requestWorker(
    () => new Worker(new URL('../workers/merge-import.worker.ts', import.meta.url), { type: 'module', name: 'fileforge-merge-import-worker' }),
    { type: 'prepare', files },
    signal,
  );
}

export function mergeFilesInWorker(
  files: MergeInput[],
  format: MergeFormat,
  includeNames: boolean,
  signal: AbortSignal,
  onProgress?: (progress: WorkerProgress) => void,
): Promise<GeneratedFile> {
  return requestWorker(
    () => new Worker(new URL('../workers/export.worker.ts', import.meta.url), { type: 'module', name: 'fileforge-merge-worker' }),
    { type: 'merge', files, format, includeNames },
    signal,
    onProgress,
  );
}

export function createArchiveInWorker(
  files: ArchiveItem[],
  folders: string[],
  signal: AbortSignal,
  onProgress?: (progress: ArchiveProgress) => void,
): Promise<Blob> {
  return requestWorker(
    () => new Worker(new URL('../workers/archive.worker.ts', import.meta.url), { type: 'module', name: 'fileforge-archive-worker' }),
    { type: 'create', files, folders },
    signal,
    (progress) => onProgress?.({ percent: progress.percent, current: 0, total: files.length }),
  );
}

export type { ImageOutput };
````

## `src/engines/images.ts`

````
import { createId } from '../core/ids';
import { detectFileType, readImageDimensions, readSvgDimensions, sanitizeSvg, validateBatch, validateImageInputType } from '../core/validation';
import { IMAGE_OUTPUTS, LIMITS, type ImageOutput } from '../core/config';
import { FileForgeError } from '../core/errors';

export interface SelectedImage {
  id: string;
  file: File;
  displayName: string;
  sourceType: string;
  sha256?: string;
}

export interface ImageProgress {
  current: number;
  total: number;
  percent: number;
  currentName?: string;
  scaled?: boolean;
  outputBytes?: number;
}

export interface ImageBatchResult {
  blob: Blob;
  successes: number;
  failures: Array<{ name: string; message: string }>;
}

interface WorkerReply {
  type: string;
  id: string;
  blob?: Blob;
  successes?: number;
  failures?: Array<{ name: string; message: string }>;
  percent?: number;
  current?: number;
  total?: number;
  currentName?: string;
  scaled?: boolean;
  outputBytes?: number;
  name?: string;
  message?: string;
}

function throwIfAborted(signal?: AbortSignal): void {
  if (signal?.aborted) throw new DOMException('Проверка отменена.', 'AbortError');
}

async function sha256File(file: File, signal?: AbortSignal): Promise<string | undefined> {
  // SubtleCrypto requires a full in-memory buffer. For larger images, skip
  // duplicate detection rather than doubling peak memory merely for a hint.
  throwIfAborted(signal);
  if (file.size > 8 * 1024 * 1024 || !globalThis.crypto?.subtle) return undefined;
  try {
    const bytes = await file.arrayBuffer();
    throwIfAborted(signal);
    const digest = await crypto.subtle.digest('SHA-256', bytes);
    throwIfAborted(signal);
    return Array.from(new Uint8Array(digest), (byte) => byte.toString(16).padStart(2, '0')).join('');
  } catch {
    if (signal?.aborted) throw new DOMException('Проверка отменена.', 'AbortError');
    // Hashing is an optional duplicate-detection enhancement, never a reason to
    // reject an otherwise valid image or compare files by weak metadata.
    return undefined;
  }
}

export async function prepareImageFiles(
  files: File[],
  existing: SelectedImage[],
  signal?: AbortSignal,
): Promise<{
  accepted: SelectedImage[];
  rejected: Array<{ name: string; reason: string }>;
}> {
  if (files.length > LIMITS.image.maxFiles) {
    throw new FileForgeError('IMAGE_INPUT_COUNT', `За один раз можно проверить не более ${LIMITS.image.maxFiles} изображений.`);
  }
  if (existing.length > LIMITS.image.maxFiles) {
    throw new FileForgeError('IMAGE_STATE_INVALID', 'Текущий список изображений превышает установленный лимит. Очисти список и повтори попытку.');
  }
  const accepted: SelectedImage[] = [];
  const rejected: Array<{ name: string; reason: string }> = [];
  const currentBytes = existing.reduce((sum, item) => sum + item.file.size, 0);
  let incomingBytes = 0;
  const knownHashes = new Set(existing.map((item) => item.sha256).filter((value): value is string => Boolean(value)));

  for (const file of files) {
    throwIfAborted(signal);
    try {
      if (existing.length + accepted.length >= LIMITS.image.maxFiles) {
        throw new FileForgeError('IMAGE_COUNT_LIMIT', `Лимит — ${LIMITS.image.maxFiles} изображений.`);
      }
      validateBatch([file], 1, LIMITS.image.maxFileBytes, LIMITS.image.maxTotalBytes);
      if (currentBytes + incomingBytes + file.size > LIMITS.image.maxTotalBytes) {
        throw new FileForgeError('IMAGE_TOTAL_LIMIT', `Общий размер изображений превышает лимит ${LIMITS.image.maxTotalBytes / 1024 / 1024} МБ.`);
      }

      const detected = await detectFileType(file);
      throwIfAborted(signal);
      validateImageInputType(detected, file);

      let safeFile = file;
      if (detected === 'svg') {
        if (file.size > LIMITS.image.maxSvgBytes) throw new FileForgeError('SVG_TOO_LARGE', `SVG превышает лимит ${LIMITS.image.maxSvgBytes / 1024 / 1024} МБ.`);
        let source: string;
        try {
          source = new TextDecoder('utf-8', { fatal: true }).decode(await file.arrayBuffer());
        } catch {
          throw new FileForgeError('SVG_INVALID_UTF8', 'SVG должен быть корректным UTF-8. Исходные байты не были изменены.');
        }
        throwIfAborted(signal);
        const clean = sanitizeSvg(source);
        readSvgDimensions(clean);
        safeFile = new File([clean], file.name, { type: 'image/svg+xml', lastModified: file.lastModified });
      } else {
        await readImageDimensions(file, detected);
        throwIfAborted(signal);
      }

      validateBatch([safeFile], 1, LIMITS.image.maxFileBytes, LIMITS.image.maxTotalBytes);
      if (currentBytes + incomingBytes + safeFile.size > LIMITS.image.maxTotalBytes) {
        throw new FileForgeError('IMAGE_TOTAL_LIMIT', 'После безопасной подготовки общий размер изображений превысит установленный лимит.');
      }

      const hash = await sha256File(safeFile, signal);
      throwIfAborted(signal);
      if (hash && knownHashes.has(hash)) {
        throw new FileForgeError('DUPLICATE_IMAGE', 'Точное содержимое этого изображения уже добавлено.');
      }
      if (hash) knownHashes.add(hash);
      accepted.push({
        id: createId('image'),
        file: safeFile,
        displayName: file.name,
        sourceType: detected,
        ...(hash ? { sha256: hash } : {}),
      });
      incomingBytes += safeFile.size;
    } catch (error) {
      if (signal?.aborted || (error instanceof Error && error.name === 'AbortError')) {
        throw new DOMException('Проверка отменена.', 'AbortError');
      }
      rejected.push({ name: file.name, reason: error instanceof Error ? error.message : 'Файл отклонён.' });
    }
  }
  return { accepted, rejected };
}

export function convertImageBatch(
  files: SelectedImage[],
  format: ImageOutput,
  quality: number,
  signal: AbortSignal,
  onProgress: (progress: ImageProgress) => void,
  onItemError: (error: { name: string; message: string }) => void,
): Promise<ImageBatchResult> {
  if (!files.length) return Promise.reject(new FileForgeError('EMPTY_IMAGE_LIST', 'Добавь хотя бы одно изображение.'));
  if (!IMAGE_OUTPUTS.includes(format)) return Promise.reject(new FileForgeError('IMAGE_OUTPUT_UNSUPPORTED', 'Выбран неподдерживаемый формат результата.'));
  if (!Number.isFinite(quality) || quality < 0.1 || quality > 1) {
    return Promise.reject(new FileForgeError('IMAGE_QUALITY_INVALID', 'Качество должно быть числом от 10 до 100 процентов.'));
  }
  try {
    validateBatch(files.map((item) => item.file), LIMITS.image.maxFiles, LIMITS.image.maxFileBytes, LIMITS.image.maxTotalBytes);
  } catch (error) {
    return Promise.reject(error);
  }
  if (typeof Worker === 'undefined') return Promise.reject(new FileForgeError('WORKER_UNAVAILABLE', 'Этот браузер не поддерживает фоновую обработку. Обнови браузер.'));

  return new Promise((resolve, reject) => {
    const id = createId('image');
    const worker = new Worker(new URL('../workers/image.worker.ts', import.meta.url), { type: 'module', name: 'fileforge-image-worker' });
    let settled = false;
    const timeout = window.setTimeout(() => {
      finish(() => reject(new FileForgeError('IMAGE_WORKER_TIMEOUT', 'Обработка изображений заняла слишком много времени. Операция остановлена.')));
    }, 10 * 60 * 1000);
    const finish = (callback: () => void) => {
      if (settled) return;
      settled = true;
      window.clearTimeout(timeout);
      signal.removeEventListener('abort', abort);
      worker.terminate();
      try {
        callback();
      } catch (error) {
        reject(error instanceof Error ? error : new Error('Ошибка завершения обработки изображения.'));
      }
    };
    const abort = () => {
      try { worker.postMessage({ type: 'cancel', id }); } catch { /* The worker may already have stopped. */ }
      finish(() => reject(new DOMException('Операция отменена.', 'AbortError')));
    };
    if (signal.aborted) {
      finish(() => reject(new DOMException('Операция отменена.', 'AbortError')));
      return;
    }
    signal.addEventListener('abort', abort, { once: true });
    worker.addEventListener('error', (event) => finish(() => reject(new Error(`Фоновый обработчик остановился: ${event.message}`))));
    worker.addEventListener('messageerror', () => finish(() => reject(new Error('Не удалось безопасно прочитать ответ фонового обработчика.'))));
    worker.addEventListener('message', (event: MessageEvent<WorkerReply>) => {
      const reply = event.data;
      if (reply.id !== id) return;
      if (reply.type === 'progress') {
        try {
          onProgress({ current: reply.current ?? 0, total: reply.total ?? files.length, percent: Math.round(((reply.current ?? 0) / (reply.total ?? files.length)) * 90), currentName: reply.currentName, scaled: reply.scaled, outputBytes: reply.outputBytes });
        } catch (error) { finish(() => reject(error instanceof Error ? error : new Error('Ошибка обновления прогресса.'))); }
      } else if (reply.type === 'zip-progress') {
        try { onProgress({ current: files.length, total: files.length, percent: 90 + Math.round((reply.percent ?? 0) / 10) }); }
        catch (error) { finish(() => reject(error instanceof Error ? error : new Error('Ошибка обновления прогресса.'))); }
      } else if (reply.type === 'item-error') {
        try {
          onItemError({ name: reply.name ?? '', message: reply.message ?? 'Ошибка изображения.' });
        } catch (error) {
          finish(() => reject(error instanceof Error ? error : new Error('Ошибка отображения результата обработки.')));
        }
      } else if (reply.type === 'complete') {
        finish(() => {
          if (!reply.blob || reply.blob.type !== 'application/zip') {
            reject(new Error('Фоновый обработчик вернул некорректный результат.'));
            return;
          }
          onProgress({ current: files.length, total: files.length, percent: 100 });
          resolve({ blob: reply.blob, successes: reply.successes ?? 0, failures: reply.failures ?? [] });
        });
      } else if (reply.type === 'cancelled') {
        finish(() => reject(new DOMException('Операция отменена.', 'AbortError')));
      } else if (reply.type === 'failure') {
        finish(() => reject(new Error(reply.message ?? 'Не удалось обработать изображения.')));
      }
    });

    try {
      worker.postMessage({
        type: 'convert', id, files: files.map((item) => ({ id: item.id, name: item.displayName, blob: item.file })),
        format, quality,
      });
    } catch (error) {
      finish(() => reject(error instanceof Error ? error : new Error('Не удалось передать изображения в фоновый обработчик.')));
    }
  });
}
````

## `src/engines/merge.ts`

````
import { LIMITS, TEXT_EXTENSIONS, type MergeFormat } from '../core/config';
import { FileForgeError } from '../core/errors';
import { extractZipEntryBounded, inspectZipCentralDirectory } from '../core/zip-security';
import { validateFileName } from '../core/validation';
import { getFileExtension } from '../core/file-names';
import { mergeTextFiles, type MergeInput, type GeneratedFile } from './text';

export interface MergePreparationResult {
  files: MergeInput[];
  skipped: Array<{ name: string; reason: string }>;
  skippedCount: number;
  totalInputBytes: number;
}

function decodeUtf8(buffer: ArrayBuffer | Uint8Array, name: string): string {
  try {
    return new TextDecoder('utf-8', { fatal: true, ignoreBOM: true }).decode(buffer);
  } catch {
    throw new FileForgeError('INVALID_UTF8', `Файл «${name}» не является корректным UTF-8. Его содержимое не было изменено или сохранено.`);
  }
}

function addSkipped(
  details: Array<{ name: string; reason: string }>,
  item: { name: string; reason: string },
): void {
  if (details.length < LIMITS.merge.maxSkippedDetails) details.push(item);
}

function validateRawInputBatch(files: File[]): void {
  let total = 0;
  for (const file of files) {
    if (!Number.isSafeInteger(file.size) || file.size < 0) {
      throw new FileForgeError('MERGE_INVALID_SIZE', `Не удалось определить размер файла «${file.name}».`);
    }
    total += file.size;
    if (!Number.isSafeInteger(total) || total > LIMITS.merge.maxTotalInputBytes) {
      throw new FileForgeError('MERGE_INPUT_TOO_LARGE', `Суммарный размер выбранных исходных файлов превышает ${LIMITS.merge.maxTotalInputBytes / 1024 / 1024} МБ. Уменьши набор файлов перед импортом.`);
    }
  }
}

function throwIfAborted(signal: AbortSignal): void {
  if (signal.aborted) throw new DOMException('Операция отменена.', 'AbortError');
}

export async function prepareMergeFiles(files: File[], signal: AbortSignal): Promise<MergePreparationResult> {
  if (!files.length) throw new FileForgeError('MERGE_EMPTY', 'Добавь текстовые файлы или ZIP-архив.');
  if (files.length > LIMITS.merge.maxFiles) throw new FileForgeError('MERGE_COUNT', `Можно выбрать не более ${LIMITS.merge.maxFiles} исходных файлов.`);
  validateRawInputBatch(files);

  const prepared: MergeInput[] = [];
  const skipped: Array<{ name: string; reason: string }> = [];
  let skippedCount = 0;
  const recordSkipped = (item: { name: string; reason: string }) => { skippedCount += 1; addSkipped(skipped, item); };
  let totalInputBytes = 0;

  for (const file of files) {
    throwIfAborted(signal);
    validateFileName(file);
    const extension = getFileExtension(file.name);
    if (extension === 'zip') {
      if (file.size > LIMITS.merge.maxZipBytes) {
        recordSkipped({ name: file.name, reason: `ZIP превышает лимит ${LIMITS.merge.maxZipBytes / 1024 / 1024} МБ.` });
        continue;
      }
      try {
        const buffer = await file.arrayBuffer();
        const entries = inspectZipCentralDirectory(buffer);
        const filesInZip = entries.filter((entry) => !entry.isDirectory);
        const supportedTextEntries = filesInZip.filter((entry) => TEXT_EXTENSIONS.has(getFileExtension(entry.name)));
        if (prepared.length + supportedTextEntries.length > LIMITS.merge.maxFiles) {
          throw new FileForgeError('MERGE_COUNT', `С учётом ZIP количество поддерживаемых текстовых файлов превысит лимит ${LIMITS.merge.maxFiles}.`);
        }

        // Treat one ZIP as an atomic input: do not leave partially imported files behind
        // if a later entry fails validation, decompression, UTF-8 decoding or CRC checks.
        const candidateFiles: MergeInput[] = [];
        const candidateSkipped: Array<{ name: string; reason: string }> = [];
        let candidateSkippedCount = 0;
        let candidateBytes = 0;
        for (const entry of filesInZip) {
          throwIfAborted(signal);
          const entryExtension = getFileExtension(entry.name);
          if (!TEXT_EXTENSIONS.has(entryExtension)) {
            candidateSkippedCount += 1;
            addSkipped(candidateSkipped, { name: `${file.name} → ${entry.name}`, reason: 'Формат не входит в список поддерживаемых текстовых файлов.' });
            continue;
          }
          const content = await extractZipEntryBounded(buffer, entry, LIMITS.merge.maxEntryBytes, signal);
          throwIfAborted(signal);
          const decoded = decodeUtf8(content, entry.name);
          candidateBytes += content.byteLength;
          if (!Number.isSafeInteger(candidateBytes) || totalInputBytes + candidateBytes > LIMITS.merge.maxTotalUncompressedBytes) {
            throw new FileForgeError('MERGE_TOTAL_TOO_LARGE', `Общий объём распакованного текста превысил ${LIMITS.merge.maxTotalUncompressedBytes / 1024 / 1024} МБ.`);
          }
          candidateFiles.push({ name: entry.name, content: decoded, size: content.byteLength, sourceArchive: file.name });
        }
        if (prepared.length + candidateFiles.length > LIMITS.merge.maxFiles) {
          throw new FileForgeError('MERGE_COUNT', `С учётом ZIP количество текстовых файлов превысит лимит ${LIMITS.merge.maxFiles}.`);
        }
        totalInputBytes += candidateBytes;
        prepared.push(...candidateFiles);
        skippedCount += candidateSkippedCount;
        for (const item of candidateSkipped) addSkipped(skipped, item);
      } catch (error) {
        if (error instanceof DOMException && error.name === 'AbortError') throw error;
        throw new FileForgeError('ZIP_REJECTED', `Архив «${file.name}» отклонён: ${error instanceof Error ? error.message : 'ошибка проверки'}`);
      }
      continue;
    }

    if (!TEXT_EXTENSIONS.has(extension)) {
      recordSkipped({ name: file.name, reason: 'Формат не поддерживается для склейки.' });
      continue;
    }
    if (file.size > LIMITS.merge.maxDirectFileBytes) {
      recordSkipped({ name: file.name, reason: `Текстовый файл превышает лимит ${LIMITS.merge.maxDirectFileBytes / 1024 / 1024} МБ.` });
      continue;
    }
    const buffer = await file.arrayBuffer();
    const content = decodeUtf8(buffer, file.name);
    // TextDecoder preserves the source UTF-8 byte sequence (BOM included);
    // using the input buffer size avoids allocating a second Blob just to count bytes.
    const actualBytes = buffer.byteLength;
    totalInputBytes += actualBytes;
    if (totalInputBytes > LIMITS.merge.maxTotalUncompressedBytes) {
      throw new FileForgeError('MERGE_TOTAL_TOO_LARGE', `Общий объём выбранного текста превысил ${LIMITS.merge.maxTotalUncompressedBytes / 1024 / 1024} МБ.`);
    }
    prepared.push({ name: file.name, content, size: actualBytes });
    if (prepared.length > LIMITS.merge.maxFiles) throw new FileForgeError('MERGE_COUNT', `Можно объединить не более ${LIMITS.merge.maxFiles} текстовых файлов.`);
  }

  if (!prepared.length) throw new FileForgeError('MERGE_NO_TEXT', 'Не найдено поддерживаемых текстовых файлов. Проверь выбранные файлы и содержимое ZIP.');
  return { files: prepared, skipped, skippedCount, totalInputBytes };
}

export async function prepareMergeBatch(files: File[], signal: AbortSignal): Promise<MergePreparationResult> {
  if (!files.length) throw new FileForgeError('MERGE_EMPTY', 'Добавь текстовые файлы или ZIP-архив.');
  if (files.length > LIMITS.merge.maxFiles) {
    throw new FileForgeError('MERGE_INPUT_COUNT', `За один раз можно проверить не более ${LIMITS.merge.maxFiles} исходных файлов.`);
  }
  validateRawInputBatch(files);

  const prepared: MergeInput[] = [];
  const skipped: Array<{ name: string; reason: string }> = [];
  let skippedCount = 0;
  const recordSkipped = (item: { name: string; reason: string }) => { skippedCount += 1; addSkipped(skipped, item); };
  let totalInputBytes = 0;

  for (const file of files) {
    throwIfAborted(signal);
    try {
      const result = await prepareMergeFiles([file], signal);
      if (prepared.length + result.files.length > LIMITS.merge.maxFiles) {
        recordSkipped({ name: file.name, reason: `Добавление превысит лимит ${LIMITS.merge.maxFiles} текстовых файлов.` });
        continue;
      }
      if (totalInputBytes + result.totalInputBytes > LIMITS.merge.maxTotalUncompressedBytes) {
        recordSkipped({ name: file.name, reason: `Добавление превысит общий лимит ${LIMITS.merge.maxTotalUncompressedBytes / 1024 / 1024} МБ.` });
        continue;
      }
      prepared.push(...result.files);
      skippedCount += result.skippedCount;
      for (const item of result.skipped) addSkipped(skipped, item);
      totalInputBytes += result.totalInputBytes;
    } catch (error) {
      if (error instanceof DOMException && error.name === 'AbortError') throw error;
      recordSkipped({ name: file.name, reason: error instanceof Error ? error.message : 'Файл отклонён.' });
    }
  }

  if (!prepared.length) {
    throw new FileForgeError('MERGE_NO_TEXT', 'Не удалось добавить поддерживаемые текстовые файлы. Проверь формат, кодировку и лимиты.');
  }
  return { files: prepared, skipped, skippedCount, totalInputBytes };
}

export function buildMergedOutput(files: MergeInput[], format: MergeFormat, includeNames: boolean): GeneratedFile {
  return mergeTextFiles(files, format, includeNames);
}
````

## `src/engines/text.ts`

````
import { LIMITS, type TextFormat, type MergeFormat } from '../core/config';
import { FileForgeError } from '../core/errors';
import { validateTextBytes } from '../core/validation';
import { getFileExtension, isWellFormedUnicode } from '../core/file-names';

export interface GeneratedFile {
  blob: Blob;
  extension: string;
  mime: string;
}

export interface MergeInput {
  name: string;
  content: string;
  size: number;
  sourceArchive?: string;
}

function escapeHtml(value: string): string {
  return value.replace(/[&<>"']/g, (character) => ({
    '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;',
  })[character]!);
}

function escapeXml(value: string): string {
  return value.replace(/[&<>"']/g, (character) => ({
    '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&apos;',
  })[character]!);
}

function utf8Length(value: string): number {
  let bytes = 0;
  for (const character of value) {
    const codePoint = character.codePointAt(0)!;
    bytes += codePoint <= 0x7f ? 1 : codePoint <= 0x7ff ? 2 : codePoint <= 0xffff ? 3 : 4;
  }
  return bytes;
}

function estimateJsonStringBytes(value: string): number {
  let bytes = 2; // Opening and closing quotes.
  for (const character of value) {
    const codePoint = character.codePointAt(0)!;
    if (character === '"' || character === '\\' || codePoint === 0x08 || codePoint === 0x09
      || codePoint === 0x0a || codePoint === 0x0c || codePoint === 0x0d) {
      bytes += 2;
    } else if (codePoint < 0x20) {
      bytes += 6;
    } else {
      bytes += codePoint <= 0x7f ? 1 : codePoint <= 0x7ff ? 2 : codePoint <= 0xffff ? 3 : 4;
    }
  }
  return bytes;
}

function estimateEscapedBytes(value: string, format: 'html' | 'xml'): number {
  let bytes = 0;
  for (const character of value) {
    if (character === '&') bytes += 5;
    else if (character === '<' || character === '>') bytes += 4;
    else if (character === '\"') bytes += 6;
    else if (character === "'") bytes += format === 'html' ? 5 : 6;
    else bytes += utf8Length(character);
  }
  return bytes;
}

const TEXT_FORMATS: ReadonlySet<string> = new Set(['txt', 'md', 'html', 'json', 'csv', 'xml']);
const MERGE_FORMATS: ReadonlySet<string> = new Set(['txt', 'md', 'html', 'json']);

function assertTextFormat(format: unknown): asserts format is TextFormat {
  if (typeof format !== 'string' || !TEXT_FORMATS.has(format)) {
    throw new FileForgeError('TEXT_FORMAT_UNSUPPORTED', 'Выбран неподдерживаемый формат текстового файла.');
  }
}

function assertMergeFormat(format: unknown): asserts format is MergeFormat {
  if (typeof format !== 'string' || !MERGE_FORMATS.has(format)) {
    throw new FileForgeError('MERGE_FORMAT_UNSUPPORTED', 'Выбран неподдерживаемый формат объединения файлов.');
  }
}

function assertOutputSize(bytes: number, limit = LIMITS.text.maxOutputBytes): void {
  if (!Number.isSafeInteger(bytes) || bytes > limit) {
    throw new Error(`Подготовленный файл превысит лимит результата ${Math.round(limit / 1024 / 1024)} МБ. Уменьши содержимое или выбери более компактный формат.`);
  }
}

function estimateTextExportBytes(text: string, format: TextFormat): number {
  switch (format) {
    case 'txt':
    case 'md':
      return utf8Length(text);
    case 'html': {
      const wrapper = '<!doctype html>\n<html lang="ru">\n<head>\n<meta charset="utf-8">\n<meta name="viewport" content="width=device-width,initial-scale=1">\n<style>body{margin:2rem auto;padding:0 1rem;max-width:72rem;font:16px/1.65 system-ui,sans-serif;color:#202124}pre{white-space:pre-wrap;overflow-wrap:anywhere;font:inherit}</style>\n</head>\n<body>\n<pre>\n</pre>\n</body>\n</html>';
      return utf8Length(wrapper) + estimateEscapedBytes(text, 'html');
    }
    case 'json':
      return estimateJsonStringBytes(text);
    case 'csv': {
      let quotes = 0;
      for (const character of text) if (character === '"') quotes += 1;
      return utf8Length(text) + 2 + quotes;
    }
    case 'xml': {
      const wrapper = '<?xml version="1.0" encoding="UTF-8"?>\n<document></document>';
      return utf8Length(wrapper) + estimateEscapedBytes(text, 'xml');
    }
    default:
      throw new FileForgeError('TEXT_FORMAT_UNSUPPORTED', 'Выбран неподдерживаемый формат текстового файла.');
  }
}


function makeGeneratedFile(content: string, mime: string, extension: string): GeneratedFile {
  const blob = new Blob([content], { type: mime });
  assertOutputSize(blob.size);
  return { blob, extension, mime };
}

function assertXmlCharacters(value: string): void {
  // XML 1.0 legal characters. Invalid C0 controls cannot be represented losslessly.
  const invalid = /[^\u0009\u000A\u000D\u0020-\uD7FF\uE000-\uFFFD\u{10000}-\u{10FFFF}]/u;
  if (invalid.test(value)) throw new Error('Текст содержит управляющие символы, запрещённые XML 1.0. Выбери TXT, MD или JSON, чтобы сохранить их без потерь.');
}

function csvField(value: string): string {
  return `"${value.replace(/"/g, '""')}"`;
}

export function convertText(text: string, format: TextFormat): GeneratedFile {
  assertTextFormat(format);
  if (typeof text !== 'string') {
    throw new FileForgeError('TEXT_INPUT_INVALID', 'Входное содержимое должно быть текстовой строкой.');
  }
  validateTextBytes(text);
  assertOutputSize(estimateTextExportBytes(text, format));
  switch (format) {
    case 'txt':
      return makeGeneratedFile(text, 'text/plain;charset=utf-8', 'txt');
    case 'md':
      return makeGeneratedFile(text, 'text/markdown;charset=utf-8', 'md');
    case 'html': {
      const html = `<!doctype html>\n<html lang="ru">\n<head>\n<meta charset="utf-8">\n<meta name="viewport" content="width=device-width,initial-scale=1">\n<style>body{margin:2rem auto;padding:0 1rem;max-width:72rem;font:16px/1.65 system-ui,sans-serif;color:#202124}pre{white-space:pre-wrap;overflow-wrap:anywhere;font:inherit}</style>\n</head>\n<body>\n<pre>${escapeHtml(text)}</pre>\n</body>\n</html>`;
      return makeGeneratedFile(html, 'text/html;charset=utf-8', 'html');
    }
    case 'json':
      return makeGeneratedFile(JSON.stringify(text), 'application/json;charset=utf-8', 'json');
    case 'csv':
      return makeGeneratedFile(csvField(text), 'text/csv;charset=utf-8', 'csv');
    case 'xml':
      assertXmlCharacters(text);
      return makeGeneratedFile(`<?xml version="1.0" encoding="UTF-8"?>\n<document>${escapeXml(text)}</document>`, 'application/xml;charset=utf-8', 'xml');
  }
}

function detectLanguage(fileName: string): string {
  const extension = getFileExtension(fileName);
  const languages: Record<string, string> = {
    js: 'javascript', mjs: 'javascript', cjs: 'javascript', ts: 'typescript', tsx: 'tsx', jsx: 'jsx',
    dockerfile: 'dockerfile', makefile: 'makefile',
    py: 'python', html: 'html', htm: 'html', css: 'css', json: 'json', csv: 'csv', xml: 'xml',
    sql: 'sql', sh: 'bash', yaml: 'yaml', yml: 'yaml', toml: 'toml', ini: 'ini', go: 'go',
    rs: 'rust', java: 'java', php: 'php', rb: 'ruby', c: 'c', cpp: 'cpp', swift: 'swift', kt: 'kotlin',
  };
  return languages[extension] ?? '';
}

function escapeMarkdownHeading(value: string): string {
  return value
    .replace(/[&<>]/g, (character) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' })[character]!)
    .replace(/[\\`*_{}\[\]()#+.!|>~-]/g, '\\$&')
    .replace(/[\r\n]+/g, ' ');
}

function escapeMarkdownFence(content: string): string {
  let longestFence = 0;
  let currentRun = 0;
  for (const character of content) {
    if (character === '`') {
      currentRun += 1;
      if (currentRun > longestFence) longestFence = currentRun;
    } else {
      currentRun = 0;
    }
  }
  return '`'.repeat(Math.max(3, longestFence + 1));
}

export function mergeTextFiles(files: MergeInput[], format: MergeFormat, includeNames: boolean): GeneratedFile {
  assertMergeFormat(format);
  if (!Array.isArray(files) || files.length === 0) {
    throw new FileForgeError('MERGE_EMPTY', 'Нет текстовых файлов для объединения.');
  }
  if (files.length > LIMITS.merge.maxFiles) {
    throw new FileForgeError('MERGE_COUNT', `Можно объединить не более ${LIMITS.merge.maxFiles} текстовых файлов.`);
  }
  if (typeof includeNames !== 'boolean') {
    throw new FileForgeError('MERGE_OPTION_INVALID', 'Параметр добавления имён файлов имеет некорректное значение.');
  }

  // Treat messages received by the export Worker as untrusted runtime data.
  // TypeScript types do not validate structured-clone messages or modified UI state.
  let totalBytes = 0;
  for (const file of files) {
    if (!file || typeof file !== 'object' || typeof file.name !== 'string' || typeof file.content !== 'string'
      || !isWellFormedUnicode(file.content) || !isWellFormedUnicode(file.name)) {
      throw new FileForgeError('MERGE_INVALID_INPUT', 'Имя или содержимое одного из файлов некорректно. Результат не создан.');
    }
    const contentBytes = utf8Length(file.content);
    if (!Number.isSafeInteger(file.size) || file.size < 0 || file.size !== contentBytes) {
      throw new FileForgeError('MERGE_SIZE_MISMATCH', `Размер текстового файла «${file.name}» не совпадает с фактическим содержимым.`);
    }
    if (contentBytes > LIMITS.merge.maxEntryBytes) {
      throw new FileForgeError('MERGE_ENTRY_TOO_LARGE', `Текстовый файл «${file.name}» превышает лимит ${LIMITS.merge.maxEntryBytes / 1024 / 1024} МБ.`);
    }
    totalBytes += contentBytes;
    if (!Number.isSafeInteger(totalBytes) || totalBytes > LIMITS.merge.maxTotalUncompressedBytes) {
      throw new FileForgeError('MERGE_TOTAL_TOO_LARGE', `Общий объём исходного текста превышает лимит ${LIMITS.merge.maxTotalUncompressedBytes / 1024 / 1024} МБ.`);
    }
  }

  // Estimate the encoded output before allocating the potentially expanded result string.
  // This matters for escaped HTML/XML/JSON and for Markdown fences around backtick-heavy text.
  let estimatedOutputBytes = 0;
  switch (format) {
    case 'txt':
      estimatedOutputBytes = totalBytes + Math.max(0, files.length - 1) * 2
        + (includeNames ? files.reduce((sum, file) => sum + utf8Length(file.name) + 1, 0) : 0);
      break;
    case 'md':
      estimatedOutputBytes = Math.max(0, files.length - 1) * 2;
      for (const file of files) {
        if (!includeNames) { estimatedOutputBytes += utf8Length(file.content); continue; }
        const fence = escapeMarkdownFence(file.content);
        const language = detectLanguage(file.name);
        const heading = escapeMarkdownHeading(file.name);
        estimatedOutputBytes += utf8Length(`## ${heading}\n\n${fence}${language}\n`)
          + utf8Length(file.content) + 1 + utf8Length(fence);
      }
      break;
    case 'html': {
      estimatedOutputBytes = utf8Length('<!doctype html>\n<html lang="ru"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><style>body{margin:2rem auto;padding:0 1rem;max-width:72rem;font:16px/1.65 system-ui,sans-serif;color:#202124}pre{white-space:pre-wrap;overflow-wrap:anywhere;font:inherit}section+section{border-top:1px solid #ddd;margin-top:2rem;padding-top:2rem}</style></head><body></body></html>')
        + Math.max(0, files.length - 1);
      for (const file of files) {
        estimatedOutputBytes += utf8Length('<section>') + utf8Length('</section>') + utf8Length('<pre>') + utf8Length('</pre>')
          + estimateEscapedBytes(file.content, 'html')
          + (includeNames ? utf8Length('<h2>') + estimateEscapedBytes(file.name, 'html') + utf8Length('</h2>') : 0);
      }
      break;
    }
    case 'json':
      estimatedOutputBytes = 2; // Opening and closing array brackets.
      if (files.length) estimatedOutputBytes += 4 + 2; // [\n  ...\n]
      for (let index = 0; index < files.length; index += 1) {
        const file = files[index]!;
        if (index > 0) estimatedOutputBytes += 4; // Comma, newline and two indentation spaces.
        if (includeNames) {
          estimatedOutputBytes += utf8Length('{\n    "name": ') + estimateJsonStringBytes(file.name)
            + utf8Length(',\n    "content": ') + estimateJsonStringBytes(file.content) + utf8Length('\n  }');
        } else {
          estimatedOutputBytes += estimateJsonStringBytes(file.content);
        }
      }
      break;
  }
  assertOutputSize(estimatedOutputBytes, LIMITS.merge.maxOutputBytes);

  let content: string;
  let mime: string;
  switch (format) {
    case 'txt':
      content = files.map((file) => includeNames ? `${file.name}\n${file.content}` : file.content).join('\n\n');
      mime = 'text/plain;charset=utf-8';
      break;
    case 'md':
      content = files.map((file) => {
        if (!includeNames) return file.content;
        const fence = escapeMarkdownFence(file.content);
        const language = detectLanguage(file.name);
        return `## ${escapeMarkdownHeading(file.name)}\n\n${fence}${language}\n${file.content}\n${fence}`;
      }).join('\n\n');
      mime = 'text/markdown;charset=utf-8';
      break;
    case 'html': {
      content = `<!doctype html>\n<html lang="ru"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><style>body{margin:2rem auto;padding:0 1rem;max-width:72rem;font:16px/1.65 system-ui,sans-serif;color:#202124}pre{white-space:pre-wrap;overflow-wrap:anywhere;font:inherit}section+section{border-top:1px solid #ddd;margin-top:2rem;padding-top:2rem}</style></head><body>${files.map((file) => `<section>${includeNames ? `<h2>${escapeHtml(file.name)}</h2>` : ''}<pre>${escapeHtml(file.content)}</pre></section>`).join('\n')}</body></html>`;
      mime = 'text/html;charset=utf-8';
      break;
    }
    case 'json':
      content = JSON.stringify(includeNames
        ? files.map((file) => ({ name: file.name, content: file.content }))
        : files.map((file) => file.content), null, 2);
      mime = 'application/json;charset=utf-8';
      break;
    default:
      throw new FileForgeError('MERGE_FORMAT_UNSUPPORTED', 'Выбран неподдерживаемый формат объединения файлов.');
  }

  const blob = new Blob([content], { type: mime });
  if (blob.size > LIMITS.merge.maxOutputBytes) throw new Error(`Результат превышает лимит ${LIMITS.merge.maxOutputBytes / 1024 / 1024} МБ. Измени набор файлов или формат.`);
  return { blob, extension: format === 'html' ? 'html' : format, mime };
}
````

## `src/main.ts`

````
import './style.css';
import { APP_TEMPLATE } from './ui/template';
import { toast } from './ui/dom';
import { setupTabs } from './ui/tabs';
import { setupTheme } from './ui/theme';
import { initImages, revokeImagePreviews } from './ui/images-tab';
import { initText } from './ui/text-tab';
import { initArchive } from './ui/archive-tab';
import { initMerge } from './ui/merge-tab';
import { initHistory } from './ui/history-panel';
import { cancelCurrentOperation } from './ui/operation';
import { revokeDownloads } from './core/download';

const app = document.querySelector<HTMLDivElement>('#app');
if (!app) throw new Error('Не найден корневой элемент приложения.');

// GitHub Pages cannot attach frame-ancestors as a response header. Refuse to
// initialize when embedded; this is defense in depth, not a substitute for X-Frame-Options.
if (window.top !== window.self) {
  app.textContent = 'FileForge нельзя открыть внутри встроенного окна. Открой сайт в отдельной вкладке.';
  throw new Error('FileForge refuses to initialize inside a frame.');
}

// The template is static. Every user-controlled string is inserted later via
// textContent, form values or typed Blob data — never interpolated into HTML.
app.innerHTML = APP_TEMPLATE;

setupTabs();
setupTheme();
initImages();
initText();
initArchive();
initMerge();
initHistory();

window.addEventListener('unhandledrejection', (event) => {
  console.error('[FileForge] Unhandled promise rejection:', event.reason);
  toast('Произошла непредвиденная ошибка. Подробности доступны в консоли разработчика.', 'error');
});

window.addEventListener('error', (event) => {
  console.error('[FileForge] Runtime error:', event.error ?? event.message);
});

window.addEventListener('beforeunload', () => {
  revokeImagePreviews();
  revokeDownloads();
});
document.addEventListener('keydown', (event) => {
  if (event.key === 'Escape') cancelCurrentOperation();
});

````

## `src/style.css`

````
:root {
  color-scheme: dark;
  --bg: #17191d;
  --bg-elevated: #1e2126;
  --surface: #22262c;
  --surface-2: #282d34;
  --border: #353b43;
  --border-soft: #2b3037;
  --text: #e8e9e7;
  --text-soft: #b2b7b8;
  --muted: #858d91;
  --accent: #9bb8ad;
  --accent-strong: #bdd2c9;
  --accent-ink: #18211e;
  --danger: #df9b98;
  --success: #9fbea9;
  --warning: #d3ba83;
  --shadow: 0 24px 70px rgba(0, 0, 0, .2);
  font-family: Inter, ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
  font-synthesis: none;
  text-rendering: optimizeLegibility;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
}

:root[data-theme="light"] {
  color-scheme: light;
  --bg: #f3f4f1;
  --bg-elevated: #fafbf8;
  --surface: #ffffff;
  --surface-2: #eff1ed;
  --border: #d8ddd7;
  --border-soft: #e5e8e2;
  --text: #262b29;
  --text-soft: #545e59;
  --muted: #626a65;
  --accent: #4b7061;
  --accent-strong: #426b5c;
  --accent-ink: #ffffff;
  --danger: #a34f4b;
  --success: #407052;
  --warning: #805a19;
  --shadow: 0 24px 70px rgba(36, 49, 42, .08);
}

* { box-sizing: border-box; }
html { min-width: 320px; scroll-behavior: smooth; }
body { margin: 0; min-width: 320px; min-height: 100vh; background: var(--bg); color: var(--text); }
button, input, select, textarea { font: inherit; }
button { cursor: pointer; }
button:disabled { cursor: not-allowed; opacity: .45; }
input, select, textarea { color: var(--text); }
:focus-visible { outline: 2px solid var(--accent); outline-offset: 3px; }
[hidden] { display: none !important; }

.shell { width: min(1020px, calc(100% - 40px)); margin: 0 auto; }
.topbar { min-height: 76px; display: flex; align-items: center; justify-content: space-between; gap: 18px; border-bottom: 1px solid var(--border-soft); }
.brand { display: inline-flex; align-items: center; gap: 11px; text-decoration: none; color: var(--text); font-size: 18px; font-weight: 650; letter-spacing: -.035em; }
.brand-mark { width: 34px; height: 34px; border-radius: 11px; display: grid; place-items: center; background: var(--accent); color: var(--accent-ink); font-size: 17px; font-weight: 800; }
.topbar-actions, .inline-actions { display: flex; align-items: center; gap: 10px; }
.privacy-chip { display: inline-flex; align-items: center; gap: 8px; padding: 8px 12px; background: var(--surface); border: 1px solid var(--border-soft); color: var(--text-soft); border-radius: 999px; font-size: 12px; }
.privacy-dot { width: 7px; height: 7px; border-radius: 50%; background: var(--success); box-shadow: 0 0 0 3px color-mix(in srgb, var(--success) 16%, transparent); }
.icon-button { width: 38px; height: 38px; border: 1px solid var(--border); border-radius: 12px; background: var(--surface); color: var(--text); font-size: 17px; }
.icon-button:hover { background: var(--surface-2); }
.theme-select, .theme-control select { min-height: 38px; padding: 0 30px 0 11px; border: 1px solid var(--border); border-radius: 11px; background: var(--surface); color: var(--text); font-size: 12px; }
.theme-control select:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }

.intro { padding: 70px 0 38px; max-width: 740px; }
.eyebrow { margin: 0 0 13px; color: var(--accent); font-size: 10px; font-weight: 750; letter-spacing: .16em; }
h1, h2, h3, p { margin-top: 0; }
h1 { max-width: 700px; margin-bottom: 16px; font-size: clamp(32px, 5.5vw, 52px); line-height: 1.08; letter-spacing: -.055em; font-weight: 650; }
h1 span { color: var(--accent); }
.intro-copy { max-width: 640px; margin: 0; color: var(--text-soft); font-size: 15px; line-height: 1.75; }
.tabs { display: flex; gap: 5px; width: fit-content; max-width: 100%; overflow-x: auto; padding: 5px; margin: 0 0 32px; border: 1px solid var(--border-soft); border-radius: 14px; background: var(--bg-elevated); scrollbar-width: none; }
.tabs::-webkit-scrollbar { display: none; }
.tab { padding: 11px 16px; border: 1px solid transparent; border-radius: 10px; color: var(--text-soft); background: transparent; white-space: nowrap; font-size: 13px; font-weight: 560; transition: background .15s ease, color .15s ease; }
.tab:hover { color: var(--text); background: var(--surface); }
.tab.active { color: var(--text); background: var(--surface-2); border-color: var(--border); box-shadow: 0 2px 5px rgba(0,0,0,.08); }
.panel { display: none; animation: appear .18s ease-out; }
.panel.active { display: block; }
@keyframes appear { from { opacity: .7; transform: translateY(3px); } to { opacity: 1; transform: translateY(0); } }

.panel-heading { display: flex; align-items: end; justify-content: space-between; gap: 20px; margin-bottom: 24px; }
.panel-heading .eyebrow { margin-bottom: 9px; }
.panel-heading h2 { margin: 0 0 8px; font-size: 24px; font-weight: 620; letter-spacing: -.04em; }
.panel-heading p:not(.eyebrow) { margin: 0; max-width: 640px; color: var(--muted); font-size: 13px; line-height: 1.6; }
.dropzone { min-height: 205px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 9px; padding: 26px 20px; border: 1px dashed color-mix(in srgb, var(--accent) 44%, var(--border)); border-radius: 19px; background: linear-gradient(135deg, color-mix(in srgb, var(--accent) 7%, var(--surface)), var(--surface)); text-align: center; color: var(--text-soft); cursor: pointer; transition: border-color .16s ease, background .16s ease, transform .16s ease; }
.dropzone:hover, .dropzone.is-dragging { border-color: var(--accent); background: color-mix(in srgb, var(--accent) 11%, var(--surface)); }
.dropzone.is-dragging { transform: scale(1.005); }
.dropzone input { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0,0,0,0); white-space: nowrap; clip-path: inset(50%); }
.dropzone:focus-within { outline: 2px solid var(--accent); outline-offset: 3px; }
.drop-icon { width: 46px; height: 46px; display: grid; place-items: center; margin-bottom: 2px; border-radius: 15px; background: color-mix(in srgb, var(--accent) 15%, var(--surface)); color: var(--accent-strong); font-size: 25px; }
.dropzone strong { color: var(--text); font-size: 15px; font-weight: 600; }
.dropzone span:not(.drop-icon) { font-size: 12px; }
.dropzone small { margin-top: 6px; color: var(--muted); font-size: 11px; }
.section-row { display: flex; align-items: center; justify-content: space-between; gap: 16px; margin: 30px 0 13px; }
.section-row h3 { margin: 0 0 5px; font-size: 14px; font-weight: 620; }
.muted { margin: 0; color: var(--muted); font-size: 12px; }
.text-button { border: 0; padding: 6px 0; background: transparent; color: var(--accent-strong); font-size: 12px; font-weight: 600; }
.text-button:hover:not(:disabled) { text-decoration: underline; }
.danger-text { color: var(--danger); }
.file-list { display: grid; gap: 7px; }
.file-row { min-width: 0; display: flex; align-items: center; gap: 12px; padding: 11px 12px; border: 1px solid var(--border-soft); border-radius: 13px; background: var(--surface); }
.file-row-icon, .file-thumb { width: 38px; height: 38px; flex: 0 0 38px; display: grid; place-items: center; object-fit: cover; border-radius: 10px; background: var(--surface-2); color: var(--accent); font-size: 17px; }
.file-row-body { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 4px; }
.file-row-name { overflow: hidden; color: var(--text); font-size: 12px; font-weight: 560; text-overflow: ellipsis; white-space: nowrap; }
.file-row-meta { color: var(--muted); font-size: 11px; }
.file-row-controls { display: flex; align-items: center; gap: 7px; }
.remove-button, .move-button { min-height: 32px; padding: 6px 9px; border: 1px solid var(--border); border-radius: 8px; background: transparent; color: var(--text-soft); font-size: 11px; }
.remove-button:hover { border-color: var(--danger); color: var(--danger); }
.move-button { width: 32px; padding: 0; font-size: 16px; }
.move-button:hover:not(:disabled) { border-color: var(--accent); color: var(--accent-strong); }
.compact-select { max-width: 150px; min-height: 32px; padding: 5px 7px; border: 1px solid var(--border); border-radius: 8px; background: var(--bg-elevated); font-size: 11px; }

.settings-card { margin-top: 18px; padding: 19px; border: 1px solid var(--border-soft); border-radius: 16px; background: var(--bg-elevated); }
.field-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; }
.field { min-width: 0; display: flex; flex-direction: column; gap: 8px; color: var(--text-soft); font-size: 12px; font-weight: 560; }
.field em { color: var(--muted); font-size: 10px; font-style: normal; font-weight: 450; }
.field input, .field select, .folder-form input { width: 100%; min-height: 42px; padding: 10px 12px; border: 1px solid var(--border); border-radius: 10px; background: var(--surface); color: var(--text); outline: none; font-size: 13px; }
.field input:focus, .field select:focus, .folder-form input:focus, .field textarea:focus { border-color: var(--accent); box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 16%, transparent); }
.field input::placeholder, .field textarea::placeholder, .folder-form input::placeholder { color: var(--muted); }
.field select { appearance: auto; }
.advanced { margin-top: 18px; border-top: 1px solid var(--border-soft); padding-top: 14px; }
.advanced summary { width: fit-content; cursor: pointer; color: var(--text-soft); font-size: 12px; font-weight: 600; }
.advanced summary:hover { color: var(--text); }
.advanced-content { padding-top: 16px; }
#qualityValue { float: right; color: var(--accent-strong); }
input[type="range"] { accent-color: var(--accent-strong); padding: 0; }
.hint { margin: 10px 0 0; color: var(--muted); font-size: 11px; line-height: 1.6; }
.hint-warning { padding: 10px 12px; border-left: 2px solid var(--warning); border-radius: 0 8px 8px 0; background: color-mix(in srgb, var(--warning) 8%, var(--surface)); color: var(--warning); }
.action-row { display: flex; align-items: center; gap: 9px; margin-top: 18px; }
.primary-button, .secondary-button { min-height: 43px; padding: 10px 16px; border-radius: 10px; font-size: 12px; font-weight: 650; transition: filter .15s ease, transform .15s ease; }
.primary-button { border: 1px solid var(--accent); background: var(--accent); color: var(--accent-ink); }
.primary-button:hover:not(:disabled) { filter: brightness(1.07); transform: translateY(-1px); }
.secondary-button { border: 1px solid var(--border); background: var(--surface); color: var(--text); }
.secondary-button:hover:not(:disabled) { background: var(--surface-2); }
.secondary-button.danger { color: var(--danger); border-color: color-mix(in srgb, var(--danger) 40%, var(--border)); }
.progress-wrap { margin-top: 17px; padding: 13px; border-radius: 11px; background: var(--surface); }
.progress-head { display: flex; align-items: center; justify-content: space-between; gap: 10px; margin-bottom: 9px; color: var(--text-soft); font-size: 11px; }
.progress-track { height: 5px; overflow: hidden; border-radius: 99px; background: var(--surface-2); }
.progress-bar { width: 0; height: 100%; border-radius: inherit; background: var(--accent); transition: width .12s linear; }

.editor-field { margin-bottom: 0; }
.editor-field textarea { width: 100%; min-height: 290px; resize: vertical; padding: 16px; border: 1px solid var(--border); border-radius: 13px; background: var(--surface); color: var(--text); font: 13px/1.65 ui-monospace, SFMono-Regular, Consolas, monospace; outline: none; tab-size: 2; }
.editor-meta { display: flex; align-items: center; justify-content: space-between; gap: 12px; margin: 10px 2px 18px; color: var(--muted); font-size: 11px; }
.folder-form { display: flex; align-items: center; gap: 8px; }
.folder-form input { flex: 1; min-width: 0; }
.archive-tools { margin: 15px 0 0; padding: 15px; border: 1px solid var(--border-soft); border-radius: 13px; background: var(--bg-elevated); }
.notice { margin-top: 14px; padding: 12px 14px; border: 1px solid color-mix(in srgb, var(--danger) 25%, var(--border)); border-radius: 11px; color: var(--text-soft); background: color-mix(in srgb, var(--danger) 6%, var(--surface)); font-size: 11px; line-height: 1.6; }
.check-field { display: flex; align-items: center; gap: 9px; margin-top: 15px; color: var(--text-soft); font-size: 12px; cursor: pointer; }
.check-field input { width: 16px; height: 16px; accent-color: var(--accent-strong); }
.history-section { margin: 40px 0 50px; padding-top: 20px; border-top: 1px solid var(--border-soft); }
.history-section summary { cursor: pointer; color: var(--text-soft); font-size: 13px; font-weight: 600; }
.history-section summary .muted { display: inline-block; margin-left: 6px; font-weight: 400; }
.history-toolbar { display: flex; justify-content: space-between; align-items: start; gap: 14px; margin: 14px 0; }
.history-toolbar .hint { margin: 0; max-width: 560px; }
.history-list { display: grid; gap: 6px; }
.history-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 11px 12px; border: 1px solid var(--border-soft); border-radius: 10px; background: var(--surface); }
.history-row-main { min-width: 0; display: flex; flex-direction: column; gap: 4px; }
.history-row strong { overflow: hidden; color: var(--text); font-size: 11px; font-weight: 580; text-overflow: ellipsis; white-space: nowrap; }
.history-row span, .history-row time { color: var(--muted); font-size: 10px; }
.history-row time { white-space: nowrap; }
.empty-state { margin: 0; color: var(--muted); font-size: 12px; }
.footer { display: flex; justify-content: space-between; gap: 12px; padding: 18px 0 26px; border-top: 1px solid var(--border-soft); color: var(--muted); font-size: 10px; }
.toast-region { position: fixed; right: 18px; bottom: 18px; z-index: 20; display: grid; gap: 7px; width: min(420px, calc(100% - 36px)); pointer-events: none; }
.toast { padding: 12px 14px; border: 1px solid var(--border); border-radius: 12px; background: var(--bg-elevated); color: var(--text); box-shadow: var(--shadow); font-size: 12px; line-height: 1.5; animation: toastIn .18s ease-out; }
.toast-success { border-left: 3px solid var(--success); }
.toast-warning { border-left: 3px solid #c6ad74; }
.toast-error { border-left: 3px solid var(--danger); }
@keyframes toastIn { from { opacity: 0; transform: translateY(6px); } to { opacity: 1; transform: translateY(0); } }
.sr-only { position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip: rect(0, 0, 0, 0); white-space: nowrap; border: 0; }

@media (max-width: 700px) {
  .shell { width: min(100% - 28px, 1020px); }
  .topbar { min-height: 66px; }
  .intro { padding: 48px 0 29px; }
  .intro-copy { font-size: 13px; }
  .tabs { width: 100%; margin-bottom: 26px; }
  .tab { flex: 1 0 auto; padding: 10px 12px; font-size: 11px; }
  .panel-heading h2 { font-size: 21px; }
  .field-grid { grid-template-columns: 1fr; }
  .settings-card { padding: 15px; }
  .dropzone { min-height: 185px; }
  .file-row { gap: 9px; padding: 9px; }
  .file-row-controls { gap: 5px; }
  .compact-select { max-width: 115px; font-size: 10px; }
  .remove-button { padding: 6px; }
  .footer { flex-direction: column; }
  .history-toolbar { flex-direction: column; }
}

@media (max-width: 440px) {
  .shell { width: calc(100% - 24px); }
  .privacy-chip { padding: 7px 9px; font-size: 10px; }
  .brand { font-size: 16px; }
  .brand-mark { width: 31px; height: 31px; }
  .icon-button { width: 35px; height: 35px; }
  .theme-control select { max-width: 142px; min-height: 35px; padding-left: 8px; font-size: 11px; }
  .intro { padding-top: 39px; }
  .section-row { align-items: flex-start; }
  .inline-actions { flex-direction: column; align-items: end; gap: 3px; }
  .file-row { flex-wrap: wrap; }
  .file-row-controls { width: 100%; justify-content: flex-end; }
  .compact-select { flex: 1; max-width: none; }
  .action-row { flex-direction: column; align-items: stretch; }
  .primary-button, .secondary-button { width: 100%; }
  .folder-form { flex-direction: column; align-items: stretch; }
  .folder-form .secondary-button { width: 100%; }
  .editor-meta { align-items: start; }
  .history-row { align-items: start; }
}

@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after { scroll-behavior: auto !important; animation-duration: .01ms !important; animation-iteration-count: 1 !important; transition-duration: .01ms !important; }
}

/* Refinements: consistent hierarchy, touch targets, system accessibility. */
.skip-link { position: fixed; z-index: 100; top: 10px; left: 10px; padding: 10px 14px; transform: translateY(-160%); border: 1px solid var(--border); border-radius: 10px; background: var(--surface); color: var(--text); text-decoration: none; box-shadow: var(--shadow); }
.skip-link:focus { transform: translateY(0); }
.task-status { display: flex; align-items: center; gap: 10px; margin: 0 0 18px; padding: 11px 14px; border: 1px solid var(--border-soft); border-radius: 12px; background: var(--surface); color: var(--text-soft); font-size: 12px; }
.task-status-indicator { width: 8px; height: 8px; flex: 0 0 8px; border-radius: 50%; background: var(--accent-strong); box-shadow: 0 0 0 4px rgba(127, 160, 145, .12); }
[aria-busy="true"] .task-status-indicator { animation: taskPulse 1.3s ease-in-out infinite; }
@keyframes taskPulse { 50% { opacity: .35; transform: scale(.8); } }
.name-preview { min-height: 16px; overflow-wrap: anywhere; color: var(--muted); font-size: 11px; line-height: 1.45; }
.name-preview[data-invalid="true"] { color: var(--danger); }
.progress-bar.indeterminate { width: 34%; animation: progressTravel 1.4s ease-in-out infinite; }
@keyframes progressTravel { from { transform: translateX(-110%); } to { transform: translateX(310%); } }
.result-notice ul, .notice ul { max-height: 190px; overflow: auto; margin: 8px 0 0; padding-left: 20px; }
.result-notice li, .notice li { overflow-wrap: anywhere; margin: 4px 0; }
.download-fallbacks { position: fixed; z-index: 18; right: 18px; bottom: 18px; display: grid; gap: 8px; width: min(430px, calc(100% - 36px)); pointer-events: none; }
.download-fallback { display: grid; gap: 7px; padding: 12px 14px; border: 1px solid var(--border); border-radius: 12px; background: var(--bg-elevated); color: var(--text-soft); box-shadow: var(--shadow); font-size: 11px; line-height: 1.45; pointer-events: auto; }
.download-fallback a { display: inline-flex; width: fit-content; max-width: 100%; overflow-wrap: anywhere; color: var(--accent-strong); font-size: 12px; font-weight: 650; text-decoration: underline; text-underline-offset: 3px; }
.download-fallbacks:empty { display: none; }
.toast-region { bottom: 18px; }
.download-fallbacks:not(:empty) + .toast-region { bottom: 150px; }
button, .dropzone, .tab, .remove-button, .move-button, .secondary-button, .primary-button { touch-action: manipulation; }
.tab, .primary-button, .secondary-button, .remove-button, .move-button { min-height: 42px; }
.file-row:focus-within { border-color: var(--accent); }
.panel:focus-visible { outline: 2px solid var(--accent); outline-offset: 5px; border-radius: 12px; }
@supports not (color: color-mix(in srgb, black, white)) {
  .dropzone { border-color: var(--border); background: var(--surface); }
  .notice, .secondary-button.danger { border-color: var(--border); }
  .field input:focus, .field select:focus, .folder-form input:focus, .field textarea:focus { box-shadow: none; }
}
@media (forced-colors: active) {
  :focus-visible { outline: 2px solid Highlight; }
  .primary-button, .secondary-button, .dropzone, .settings-card, .file-row, .tabs { border: 1px solid ButtonText; }
  .privacy-dot, .task-status-indicator { background: Highlight; box-shadow: none; }
}
@media (max-width: 700px) {
  .download-fallbacks { right: 12px; bottom: 12px; width: calc(100% - 24px); }
  .download-fallbacks:not(:empty) + .toast-region { bottom: 142px; }
  .task-status { font-size: 11px; }
  .editor-field textarea { min-height: 230px; }
}
@media (prefers-reduced-motion: reduce) {
  [aria-busy="true"] .task-status-indicator, .progress-bar.indeterminate { animation: none; }
}
````

## `src/ui/archive-tab.ts`

````
import { createId } from '../core/ids';
import { LIMITS } from '../core/config';
import { validateFileName, validateFileSize, formatBytes } from '../core/validation';
import { sanitizePathSegment } from '../core/file-names';
import { downloadBlob } from '../core/download';
import { toUserMessage, isAbortError } from '../core/errors';
import { autoSortFolder } from '../engines/archive';
import { createArchiveInWorker } from '../engines/background';
import { state } from './state';
import { $, getOutputName, makeFileRow, makeRemoveButton, resetProgress, setProgress, setupDropzone, setupNamePreview, toast } from './dom';
import { beginOperation, finishOperation, isBusy } from './operation';
import { saveOperation } from './history-panel';

function folderNames(): string[] {
  return Array.from(new Set([
    ...state.archiveFolders,
    ...state.archive.map((item) => item.folder).filter(Boolean),
  ]));
}

function renderArchive(): void {
  const list = $('archiveList');
  list.replaceChildren();
  const folders = folderNames();

  for (const item of state.archive) {
    const row = makeFileRow(item.name, item.file.size, '▤');
    const controls = document.createElement('div');
    controls.className = 'file-row-controls';
    const select = document.createElement('select');
    select.className = 'compact-select';
    select.setAttribute('aria-label', `Папка для ${item.name}`);
    const rootOption = document.createElement('option');
    rootOption.value = '';
    rootOption.textContent = 'Корень архива';
    select.append(rootOption);
    for (const folder of folders) {
      const option = document.createElement('option');
      option.value = folder;
      option.textContent = folder;
      select.append(option);
    }
    select.value = item.folder;
    select.addEventListener('change', () => {
      if (isBusy()) return;
      item.folder = select.value;
      renderArchiveStats();
    });
    controls.append(select, makeRemoveButton(item.name, () => {
      if (isBusy()) return;
      state.archive = state.archive.filter((entry) => entry.id !== item.id);
      renderArchive();
    }));
    row.append(controls);
    list.append(row);
  }

  const totalBytes = state.archive.reduce((sum, item) => sum + item.file.size, 0);
  $('archiveStats').textContent = state.archive.length
    ? `${state.archive.length} файлов · ${formatBytes(totalBytes)} из ${formatBytes(LIMITS.archive.maxTotalBytes)} · ${folders.length} папок`
    : 'Пока ничего не добавлено';
  $('archiveClear').toggleAttribute('disabled', !state.archive.length || isBusy());
  $('archiveSort').toggleAttribute('disabled', !state.archive.length || isBusy());
  $('archiveTools').hidden = !state.archive.length;
  $('archiveSettings').hidden = !state.archive.length;
  $('archiveRun').toggleAttribute('disabled', isBusy() || !state.archive.length);
  $('archiveFiles').toggleAttribute('disabled', isBusy());
}

function renderArchiveStats(): void {
  const folders = folderNames();
  const totalBytes = state.archive.reduce((sum, item) => sum + item.file.size, 0);
  $('archiveStats').textContent = `${state.archive.length} файлов · ${formatBytes(totalBytes)} из ${formatBytes(LIMITS.archive.maxTotalBytes)} · ${folders.length} папок`;
}

function addArchiveFiles(files: File[]): void {
  if (isBusy()) {
    toast('Дождись завершения текущей операции.', 'warning');
    return;
  }
  if (files.length > LIMITS.archive.maxFiles) {
    toast(`За один раз можно выбрать не более ${LIMITS.archive.maxFiles} файлов.`, 'warning');
    return;
  }
  const rejected: string[] = [];
  for (const file of files) {
    try {
      if (state.archive.length >= LIMITS.archive.maxFiles) throw new Error(`Лимит — ${LIMITS.archive.maxFiles} файлов.`);
      validateFileName(file);
      validateFileSize(file, LIMITS.archive.maxFileBytes);
      const total = state.archive.reduce((sum, item) => sum + item.file.size, 0) + file.size;
      if (total > LIMITS.archive.maxTotalBytes) throw new Error(`Общий размер выбранных файлов превысит ${formatBytes(LIMITS.archive.maxTotalBytes)}.`);
      state.archive.push({ id: createId('archive'), file, name: file.name, folder: '' });
    } catch (error) {
      rejected.push(`${file.name}: ${toUserMessage(error)}`);
    }
  }
  renderArchive();
  if (state.archive.length) toast(`В архиве файлов: ${state.archive.length}.`, 'success');
  rejected.slice(0, 4).forEach((message) => toast(message, 'warning'));
  if (rejected.length > 4) toast(`Ещё отклонено файлов: ${rejected.length - 4}.`, 'warning');
}

async function runArchive(): Promise<void> {
  if (!state.archive.length || !beginOperation('archive')) return;
  const controller = new AbortController();
  state.activeAbort = controller;
  try {
    const filename = getOutputName('archiveOutputName', 'fileforge-archive', 'zip');
    $('archiveCancel').hidden = false;
    setProgress('archive', 0, 'Подготовка файлов…');
    const blob = await createArchiveInWorker(
      state.archive,
      state.archiveFolders,
      controller.signal,
      (progress) => setProgress('archive', progress.percent, progress.percent < 20 ? 'Добавление файлов…' : 'Формирование ZIP-архива…'),
    );
    if (!(blob instanceof Blob) || blob.type !== 'application/zip' || blob.size < 22 || blob.size > LIMITS.archive.maxOutputBytes) {
      throw new Error('ZIP-результат не прошёл проверку типа или размера. Файл не сохранён.');
    }
    setProgress('archive', 100, 'Архив готов к скачиванию.');
    downloadBlob(blob, filename);
    saveOperation('archive', filename, 'ZIP', blob.size, state.archive.length);
    toast(`Архив ${filename} создан.`, 'success');
  } catch (error) {
    if (isAbortError(error)) toast('Создание архива отменено.', 'warning');
    else toast(toUserMessage(error), 'error');
  } finally {
    $('archiveCancel').hidden = true;
    finishOperation('archive');
    window.setTimeout(() => resetProgress('archive'), 1800);
    renderArchive();
  }
}

export function initArchive(): void {
  setupDropzone('archiveDrop', 'archiveFiles', addArchiveFiles);
  $('archiveClear').addEventListener('click', () => {
    if (isBusy()) return;
    state.archive = [];
    state.archiveFolders = [];
    renderArchive();
  });
  $('archiveSort').addEventListener('click', () => {
    if (isBusy()) return;
    state.archive.forEach((item) => { item.folder = autoSortFolder(item.name); });
    state.archiveFolders = Array.from(new Set(state.archive.map((item) => item.folder).filter(Boolean)));
    renderArchive();
    toast('Файлы распределены по категориям.', 'success');
  });
  $('folderForm').addEventListener('submit', (event) => {
    event.preventDefault();
    if (isBusy()) return;
    const input = $('folderName') as HTMLInputElement;
    const rawValue = input.value.trim();
    if (!rawValue) {
      toast('Введи название папки.', 'warning');
      return;
    }
    const normalized = sanitizePathSegment(rawValue, 'folder');
    const safe = normalized.filename.slice(0, 40).replace(/[. ]+$/g, '');
    if (!safe) {
      toast('Название папки недопустимо.', 'warning');
      return;
    }
    const existing = new Set(folderNames().map((folder) => folder.toLocaleLowerCase('ru-RU')));
    if (existing.size >= LIMITS.archive.maxFolders) {
      toast(`В ZIP можно создать не более ${LIMITS.archive.maxFolders} уникальных папок, включая папки, назначенные файлам.`, 'warning');
      return;
    }
    if (existing.has(safe.toLocaleLowerCase('ru-RU'))) {
      toast('Такая папка уже существует.', 'warning');
      return;
    }
    state.archiveFolders.push(safe);
    input.value = '';
    renderArchive();
    toast(`Папка «${safe}» добавлена.`, 'success');
  });
  $('archiveRun').addEventListener('click', () => void runArchive());
  $('archiveCancel').addEventListener('click', () => state.activeAbort?.abort());
  setupNamePreview('archiveOutputName', 'archiveOutputPreview', 'fileforge-archive', () => 'zip');
  renderArchive();
}
````

## `src/ui/dom.ts`

````
import { automaticBase, normalizeOutputFilename } from '../core/file-names';
import { formatBytes } from '../core/validation';
import type { OperationKind } from './state';

export const $ = <T extends HTMLElement = HTMLElement>(id: string): T => {
  const element = document.getElementById(id);
  if (!element) throw new Error(`Не найден элемент интерфейса: ${id}`);
  return element as T;
};

export function toast(message: string, type: 'success' | 'warning' | 'error' | 'info' = 'info'): void {
  const region = $('toastRegion');
  while (region.childElementCount >= 4) region.firstElementChild?.remove();
  const node = document.createElement('div');
  node.className = `toast toast-${type}`;
  node.setAttribute('role', type === 'error' ? 'alert' : 'status');
  node.textContent = message;
  region.append(node);
  window.setTimeout(() => node.remove(), 6500);
}

export function setProgress(prefix: string, percent: number, label: string, detail = ''): void {
  const bounded = Math.min(100, Math.max(0, percent));
  $(`${prefix}Progress`).hidden = false;
  $(`${prefix}ProgressBar`).style.width = `${bounded}%`;
  $(`${prefix}ProgressValue`).textContent = `${Math.round(bounded)}%`;
  $(`${prefix}ProgressLabel`).textContent = label;
  const track = document.getElementById(`${prefix}ProgressTrack`);
  track?.setAttribute('aria-valuenow', String(Math.round(bounded)));
  const detailElement = document.getElementById(`${prefix}ProgressDetail`);
  if (detailElement) detailElement.textContent = detail;
}

export function setIndeterminateProgress(prefix: string, label: string): void {
  $(`${prefix}Progress`).hidden = false;
  $(`${prefix}ProgressBar`).classList.add('indeterminate');
  $(`${prefix}ProgressValue`).textContent = '…';
  $(`${prefix}ProgressLabel`).textContent = label;
  const track = document.getElementById(`${prefix}ProgressTrack`);
  track?.removeAttribute('aria-valuenow');
}

export function resetProgress(prefix: string): void {
  const wrap = document.getElementById(`${prefix}Progress`);
  if (wrap) wrap.hidden = true;
  const bar = document.getElementById(`${prefix}ProgressBar`);
  if (bar) {
    bar.style.width = '0%';
    bar.classList.remove('indeterminate');
  }
  const value = document.getElementById(`${prefix}ProgressValue`);
  if (value) value.textContent = '0%';
  document.getElementById(`${prefix}ProgressTrack`)?.setAttribute('aria-valuenow', '0');
}

export function getOutputName(inputId: string, prefix: string, extension: string): string {
  const field = $(inputId) as HTMLInputElement;
  const currentAutomaticBase = field.dataset['automaticBase'] ?? automaticBase(prefix);
  const result = normalizeOutputFilename(field.value, extension, currentAutomaticBase);
  if (result.warnings.length) toast(result.warnings.join(' '), 'warning');

  // Keep the preview and the actual download name identical. After a result is
  // prepared, rotate the automatic suggestion for the next run.
  field.dataset['automaticBase'] = automaticBase(prefix);
  const previewId = field.dataset['namePreview'];
  const preview = previewId ? document.getElementById(previewId) : null;
  if (preview && !field.value.trim()) {
    const nextName = normalizeOutputFilename('', extension, field.dataset['automaticBase']).filename;
    preview.textContent = `Следующее автоматическое имя: ${nextName}`;
  }

  return result.filename;
}

export function setupNamePreview(
  inputId: string,
  previewId: string,
  prefix: string,
  extension: () => string,
  watchChangeIds: string[] = [],
): void {
  const input = $(inputId) as HTMLInputElement;
  const preview = $(previewId);
  input.dataset['namePreview'] = previewId;
  input.dataset['automaticBase'] ??= automaticBase(prefix);
  const update = () => {
    try {
      const ext = extension();
      const automatic = input.dataset['automaticBase'] ?? automaticBase(prefix);
      const result = normalizeOutputFilename(input.value, ext, automatic);
      preview.textContent = input.value.trim()
        ? `Будет сохранено как: ${result.filename}`
        : `Автоматическое имя: ${result.filename}`;
      preview.dataset['invalid'] = 'false';
    } catch {
      preview.textContent = 'Проверь имя файла.';
      preview.dataset['invalid'] = 'true';
    }
  };
  input.addEventListener('input', update);
  for (const id of watchChangeIds) $(id).addEventListener('change', update);
  update();
}

export function makeFileRow(name: string, size: number, suffix?: string): HTMLDivElement {
  const row = document.createElement('div');
  row.className = 'file-row';
  const icon = document.createElement('span');
  icon.className = 'file-row-icon';
  icon.setAttribute('aria-hidden', 'true');
  icon.textContent = suffix ?? '▧';
  const body = document.createElement('div');
  body.className = 'file-row-body';
  const title = document.createElement('strong');
  title.className = 'file-row-name';
  title.textContent = name;
  title.title = name;
  const meta = document.createElement('span');
  meta.className = 'file-row-meta';
  meta.textContent = formatBytes(size);
  body.append(title, meta);
  row.append(icon, body);
  return row;
}

export function makeRemoveButton(label: string, onClick: () => void): HTMLButtonElement {
  const button = document.createElement('button');
  button.className = 'remove-button';
  button.type = 'button';
  button.textContent = 'Удалить';
  button.setAttribute('aria-label', `Удалить ${label}`);
  button.addEventListener('click', onClick);
  return button;
}

export function setupDropzone(
  zoneId: string,
  inputId: string,
  onFiles: (files: File[]) => void | Promise<void>,
): void {
  const zone = $(zoneId);
  const input = $(inputId) as HTMLInputElement;
  input.addEventListener('change', () => {
    if (input.files?.length) void onFiles(Array.from(input.files));
    input.value = '';
  });
  for (const eventName of ['dragenter', 'dragover']) {
    zone.addEventListener(eventName, (event) => {
      event.preventDefault();
      zone.classList.add('is-dragging');
    });
  }
  for (const eventName of ['dragleave', 'dragend']) {
    zone.addEventListener(eventName, (event) => {
      event.preventDefault();
      const relatedTarget = (event as DragEvent).relatedTarget;
      if (!(relatedTarget instanceof Node) || !zone.contains(relatedTarget)) zone.classList.remove('is-dragging');
    });
  }
  zone.addEventListener('drop', (event) => {
    event.preventDefault();
    zone.classList.remove('is-dragging');
    const files = Array.from((event as DragEvent).dataTransfer?.files ?? []);
    if (files.length) void onFiles(files);
  });
}

export function setBusyStatus(kind: OperationKind | null): void {
  const status = $('globalTaskStatus');
  status.hidden = kind === null;
  $('globalTaskStatusText').textContent = kind === null
    ? ''
    : ({
      images: 'Преобразование изображений…',
      archive: 'Создание ZIP-архива…',
      text: 'Подготовка текстового файла…',
      merge: 'Объединение документов…',
    } satisfies Record<OperationKind, string>)[kind];
  $('appMain')?.setAttribute('aria-busy', String(kind !== null));
}
````

## `src/ui/history-panel.ts`

````
import { clearHistory, saveHistory, type HistoryEntry } from '../core/history';
import { formatBytes } from '../core/validation';
import { state } from './state';
import { $, toast } from './dom';

export function saveOperation(
  operation: HistoryEntry['operation'],
  filename: string,
  format: string,
  bytes: number,
  itemCount?: number,
): void {
  state.history = saveHistory({ operation, filename, format, bytes, itemCount });
  renderHistory();
}

export function renderHistory(): void {
  const target = $('historyList');
  target.replaceChildren();
  $('historyCount').textContent = String(state.history.length);
  if (!state.history.length) {
    const empty = document.createElement('p');
    empty.className = 'empty-state';
    empty.textContent = 'История пока пуста.';
    target.append(empty);
    return;
  }

  for (const item of state.history) {
    const row = document.createElement('div');
    row.className = 'history-row';
    const details = document.createElement('div');
    details.className = 'history-row-main';
    const name = document.createElement('strong');
    name.textContent = item.filename;
    const meta = document.createElement('span');
    meta.textContent = `${item.operation.toUpperCase()} · ${item.format} · ${formatBytes(item.bytes)}${item.itemCount ? ` · ${item.itemCount} шт.` : ''}`;
    details.append(name, meta);
    const date = document.createElement('time');
    date.dateTime = new Date(item.timestamp).toISOString();
    date.textContent = new Date(item.timestamp).toLocaleString('ru-RU', {
      day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit',
    });
    row.append(details, date);
    target.append(row);
  }
}

export function initHistory(): void {
  renderHistory();
  $('historyClear').addEventListener('click', () => {
    clearHistory();
    state.history = [];
    renderHistory();
    toast('История операций очищена.', 'success');
  });
}
````

## `src/ui/images-tab.ts`

````
import { LIMITS, type ImageOutput } from '../core/config';
import { downloadBlob } from '../core/download';
import { formatBytes } from '../core/validation';
import { isAbortError, toUserMessage } from '../core/errors';
import { prepareImageFiles, convertImageBatch, type ImageProgress } from '../engines/images';
import { state } from './state';
import { $, makeFileRow, makeRemoveButton, resetProgress, setProgress, setupDropzone, toast, getOutputName, setupNamePreview } from './dom';
import { beginOperation, finishOperation, isBusy } from './operation';
import { saveOperation } from './history-panel';

const imagePreviewUrls = new Map<string, string>();

function revokeRemovedImagePreviews(): void {
  const activeIds = new Set(state.images.map((item) => item.id));
  for (const [id, url] of imagePreviewUrls) {
    if (!activeIds.has(id)) {
      URL.revokeObjectURL(url);
      imagePreviewUrls.delete(id);
    }
  }
}

function renderImages(): void {
  revokeRemovedImagePreviews();
  const list = $('imageList');
  list.replaceChildren();
  for (const item of state.images) {
    const row = makeFileRow(item.displayName, item.file.size, '▧');
    const image = document.createElement('img');
    image.className = 'file-thumb';
    const url = imagePreviewUrls.get(item.id) ?? URL.createObjectURL(item.file);
    imagePreviewUrls.set(item.id, url);
    image.src = url;
    image.alt = '';
    image.loading = 'lazy';
    row.prepend(image);
    row.append(makeRemoveButton(item.displayName, () => {
      if (isBusy() || state.imagePreparing) return;
      state.images = state.images.filter((entry) => entry.id !== item.id);
      renderImages();
    }));
    list.append(row);
  }

  const bytes = state.images.reduce((sum, item) => sum + item.file.size, 0);
  const imageSummary = state.images.length
    ? `${state.images.length} файлов · ${formatBytes(bytes)} из ${formatBytes(LIMITS.image.maxTotalBytes)}`
    : 'Пока ничего не добавлено';
  $('imageCount').textContent = state.imagePreparing ? `${imageSummary} · проверка новой группы…` : imageSummary;
  $('imageList').setAttribute('aria-busy', String(state.imagePreparing));
  $('imagePrepareCancel').hidden = !state.imagePreparing;
  $('imageClear').toggleAttribute('disabled', !state.images.length || isBusy() || state.imagePreparing);
  $('imageSettings').hidden = !state.images.length;
  $('imageRun').toggleAttribute('disabled', !state.images.length || isBusy() || state.imagePreparing);
  $('imageFiles').toggleAttribute('disabled', isBusy() || state.imagePreparing);
  updateImageQualityVisibility();
}

async function addImages(files: File[]): Promise<void> {
  if (isBusy()) {
    toast('Дождись завершения текущей операции.', 'warning');
    return;
  }
  if (state.imagePreparing) {
    toast('Проверка предыдущей группы изображений ещё выполняется.', 'warning');
    return;
  }
  state.imagePreparing = true;
  const controller = new AbortController();
  state.imagePrepareAbort = controller;
  renderImages();
  try {
    const result = await prepareImageFiles(files, state.images, controller.signal);
    state.images.push(...result.accepted);
    for (const rejected of result.rejected.slice(0, 5)) {
      toast(`${rejected.name}: ${rejected.reason}`, 'warning');
    }
    if (result.rejected.length > 5) toast(`Ещё отклонено изображений: ${result.rejected.length - 5}.`, 'warning');
    if (result.accepted.length) toast(`Добавлено изображений: ${result.accepted.length}.`, 'success');
  } catch (error) {
    if (isAbortError(error)) toast('Проверка изображений отменена. Новая группа не добавлена.', 'warning');
    else toast(toUserMessage(error), 'error');
  } finally {
    state.imagePrepareAbort = null;
    state.imagePreparing = false;
    renderImages();
  }
}

function updateImageQualityVisibility(): void {
  const format = ($('imageFormat') as HTMLSelectElement).value;
  $('qualityField').hidden = format === 'png';
}

function showImageFailures(failures: Array<{ name: string; message: string }>): void {
  const target = $('imageFailures');
  target.replaceChildren();
  if (!failures.length) {
    target.hidden = true;
    return;
  }
  const heading = document.createElement('strong');
  heading.textContent = `Не удалось обработать: ${failures.length}`;
  const list = document.createElement('ul');
  for (const failure of failures.slice(0, 8)) {
    const item = document.createElement('li');
    item.textContent = `${failure.name}: ${failure.message}`;
    list.append(item);
  }
  target.append(heading, list);
  if (failures.length > 8) {
    const remaining = document.createElement('p');
    remaining.textContent = `Других ошибок: ${failures.length - 8}.`;
    target.append(remaining);
  }
  target.hidden = false;
}

async function runImageConversion(): Promise<void> {
  if (state.imagePreparing) {
    toast('Сначала дождись завершения проверки добавленных изображений.', 'warning');
    return;
  }
  if (!state.images.length || !beginOperation('images')) return;
  const controller = new AbortController();
  state.activeAbort = controller;
  const failures: Array<{ name: string; message: string }> = [];
  try {
    const format = ($('imageFormat') as HTMLSelectElement).value as ImageOutput;
    const quality = Number(($('imageQuality') as HTMLInputElement).value) / 100;
    const filename = getOutputName('imageOutputName', 'fileforge-images', 'zip');
    $('imageCancel').hidden = false;
    $('imageProgress').hidden = false;
    const result = await convertImageBatch(
      state.images,
      format,
      quality,
      controller.signal,
      (progress: ImageProgress) => setProgress(
        'image', progress.percent,
        progress.currentName ? `Обработка: ${progress.currentName}` : 'Упаковка результатов…',
        progress.outputBytes
          ? `Подготовлено ${formatBytes(progress.outputBytes)}${progress.scaled ? ' · изображение уменьшено до безопасного размера' : ''}`
          : '',
      ),
      (error) => failures.push(error),
    );
    showImageFailures(result.failures.length ? result.failures : failures);
    downloadBlob(result.blob, filename);
    saveOperation('image', filename, format.toUpperCase(), result.blob.size, result.successes);
    toast(`Готово: ${result.successes} изображений сохранено в ${filename}.`, result.failures.length ? 'warning' : 'success');
  } catch (error) {
    if (isAbortError(error)) toast('Обработка отменена. Файл не создан.', 'warning');
    else toast(toUserMessage(error), 'error');
  } finally {
    $('imageCancel').hidden = true;
    finishOperation('images');
    window.setTimeout(() => resetProgress('image'), 1800);
    renderImages();
  }
}

export function revokeImagePreviews(): void {
  for (const url of imagePreviewUrls.values()) URL.revokeObjectURL(url);
  imagePreviewUrls.clear();
}

export function initImages(): void {
  setupDropzone('imageDrop', 'imageFiles', addImages);
  $('imageClear').addEventListener('click', () => {
    if (isBusy() || state.imagePreparing) return;
    state.images = [];
    renderImages();
    $('imageFailures').hidden = true;
  });
  $('imageFormat').addEventListener('change', updateImageQualityVisibility);
  $('imageQuality').addEventListener('input', () => {
    $('qualityValue').textContent = `${($('imageQuality') as HTMLInputElement).value}%`;
  });
  $('imageRun').addEventListener('click', () => void runImageConversion());
  $('imageCancel').addEventListener('click', () => state.activeAbort?.abort());
  $('imagePrepareCancel').addEventListener('click', () => state.imagePrepareAbort?.abort());
  setupNamePreview('imageOutputName', 'imageOutputPreview', 'fileforge-images', () => 'zip');
  renderImages();
}
````

## `src/ui/merge-tab.ts`

````
import { LIMITS } from '../core/config';
import { mergeFilesInWorker, prepareMergeInWorker } from '../engines/background';
import { formatBytes } from '../core/validation';
import { downloadBlob } from '../core/download';
import { toUserMessage, isAbortError } from '../core/errors';
import { state } from './state';
import { $, getOutputName, makeFileRow, makeRemoveButton, resetProgress, setIndeterminateProgress, setupDropzone, setupNamePreview, toast } from './dom';
import { beginOperation, finishOperation, isBusy } from './operation';
import { saveOperation } from './history-panel';

function renderMerge(): void {
  const list = $('mergeList');
  list.replaceChildren();
  state.merge.forEach((item, index) => {
    const row = makeFileRow(item.name, item.size, '≡');
    const controls = document.createElement('div');
    controls.className = 'file-row-controls';
    const up = document.createElement('button');
    up.className = 'move-button';
    up.type = 'button';
    up.textContent = '↑';
    up.disabled = index === 0 || isBusy();
    up.setAttribute('aria-label', `Переместить ${item.name} выше`);
    up.addEventListener('click', () => {
      if (isBusy() || index === 0) return;
      [state.merge[index - 1], state.merge[index]] = [state.merge[index]!, state.merge[index - 1]!];
      renderMerge();
    });
    const down = document.createElement('button');
    down.className = 'move-button';
    down.type = 'button';
    down.textContent = '↓';
    down.disabled = index === state.merge.length - 1 || isBusy();
    down.setAttribute('aria-label', `Переместить ${item.name} ниже`);
    down.addEventListener('click', () => {
      if (isBusy() || index === state.merge.length - 1) return;
      [state.merge[index], state.merge[index + 1]] = [state.merge[index + 1]!, state.merge[index]!];
      renderMerge();
    });
    controls.append(up, down, makeRemoveButton(item.name, () => {
      if (isBusy()) return;
      state.merge.splice(index, 1);
      renderMerge();
    }));
    row.append(controls);
    list.append(row);
  });

  const bytes = state.merge.reduce((sum, item) => sum + item.size, 0);
  const mergeSummary = state.merge.length
    ? `${state.merge.length} текстовых файлов · ${formatBytes(bytes)} из ${formatBytes(LIMITS.merge.maxTotalUncompressedBytes)}`
    : 'Пока ничего не добавлено';
  $('mergeStats').textContent = state.mergePreparing ? `${mergeSummary} · проверка новой группы…` : mergeSummary;
  list.setAttribute('aria-busy', String(state.mergePreparing));
  $('mergeClear').toggleAttribute('disabled', !state.merge.length || isBusy() || state.mergePreparing);
  $('mergeSettings').hidden = !state.merge.length;
  $('mergeFiles').toggleAttribute('disabled', isBusy() || state.mergePreparing);
  $('mergeRun').toggleAttribute('disabled', !state.merge.length || isBusy() || state.mergePreparing);

  const notice = $('mergeSkipped');
  notice.hidden = state.mergeSkippedCount === 0;
  notice.replaceChildren();
  if (state.mergeSkippedCount) {
    const title = document.createElement('strong');
    title.textContent = `Не добавлено элементов: ${state.mergeSkippedCount}`;
    const details = document.createElement('ul');
    for (const skipped of state.mergeSkipped.slice(0, 8)) {
      const item = document.createElement('li');
      item.textContent = `${skipped.name}: ${skipped.reason}`;
      details.append(item);
    }
    notice.append(title, details);
    if (state.mergeSkippedCount > Math.min(8, state.mergeSkipped.length)) {
      const remaining = document.createElement('p');
      remaining.textContent = `Других пропусков: ${state.mergeSkippedCount - Math.min(8, state.mergeSkipped.length)}. Подробности ограничены, чтобы не перегружать интерфейс.`;
      notice.append(remaining);
    }
  }
}

async function addMergeFiles(files: File[]): Promise<void> {
  if (isBusy()) {
    toast('Дождись завершения текущей операции.', 'warning');
    return;
  }
  if (state.mergePreparing) {
    toast('Проверка предыдущей группы файлов ещё выполняется.', 'warning');
    return;
  }
  if (files.length > LIMITS.merge.maxFiles) {
    toast(`За один раз можно выбрать не более ${LIMITS.merge.maxFiles} исходных файлов.`, 'warning');
    return;
  }

  state.mergePreparing = true;
  renderMerge();
  const controller = new AbortController();
  state.mergePrepareAbort = controller;
  $('mergePrepareCancel').hidden = false;
  try {
    const result = await prepareMergeInWorker(files, controller.signal);
    const availableSlots = Math.max(0, LIMITS.merge.maxFiles - state.merge.length);
    const acceptedFiles = result.files.slice(0, availableSlots);
    const overflowFiles = result.files.slice(availableSlots);
    let runningBytes = state.merge.reduce((sum, item) => sum + item.size, 0);
    const withinTotalLimit = [] as typeof acceptedFiles;
    let additionalSkippedCount = 0;
    for (const item of acceptedFiles) {
      if (runningBytes + item.size > LIMITS.merge.maxTotalUncompressedBytes) {
        result.skipped.push({ name: item.name, reason: 'Добавление превысит общий лимит распакованного текста.' });
        additionalSkippedCount += 1;
        continue;
      }
      withinTotalLimit.push(item);
      runningBytes += item.size;
    }
    result.skipped.push(...overflowFiles.map((item) => ({ name: item.name, reason: `Превышен лимит ${LIMITS.merge.maxFiles} текстовых файлов.` })));
    additionalSkippedCount += overflowFiles.length;
    state.merge.push(...withinTotalLimit);
    const remainingDetailSlots = Math.max(0, LIMITS.merge.maxSkippedDetails - state.mergeSkipped.length);
    state.mergeSkipped.push(...result.skipped.slice(0, remainingDetailSlots));
    const currentSkippedCount = result.skippedCount + additionalSkippedCount;
    state.mergeSkippedCount += currentSkippedCount;
    if (withinTotalLimit.length) toast(`Добавлено текстовых файлов: ${withinTotalLimit.length}.`, 'success');
    if (currentSkippedCount) toast(`Есть пропуски: ${currentSkippedCount}. Подробности показаны под списком.`, 'warning');
  } catch (error) {
    if (isAbortError(error)) toast('Проверка и импорт файлов отменены.', 'warning');
    else toast(toUserMessage(error), 'error');
  } finally {
    state.mergePrepareAbort = null;
    state.mergePreparing = false;
    $('mergePrepareCancel').hidden = true;
    renderMerge();
  }
}

async function runMerge(): Promise<void> {
  if (state.mergePreparing) {
    toast('Сначала дождись завершения проверки и импорта файлов.', 'warning');
    return;
  }
  if (!state.merge.length || !beginOperation('merge')) return;
  const controller = new AbortController();
  state.activeAbort = controller;
  try {
    const format = ($('mergeFormat') as HTMLSelectElement).value as 'txt' | 'md' | 'html' | 'json';
    const includeNames = ($('mergeIncludeNames') as HTMLInputElement).checked;
    const filename = getOutputName('mergeOutputName', 'fileforge-merged', format);
    $('mergeCancel').hidden = false;
    setIndeterminateProgress('merge', 'Объединение в фоновом потоке…');
    const result = await mergeFilesInWorker(state.merge, format, includeNames, controller.signal);
    if (!(result.blob instanceof Blob) || result.extension !== format || result.blob.type !== result.mime) {
      throw new Error('Фоновый обработчик вернул результат с некорректным типом или расширением.');
    }
    if (result.blob.size > LIMITS.merge.maxOutputBytes) {
      throw new Error('Результат превысил установленный лимит. Файл не сохранён.');
    }
    downloadBlob(result.blob, filename);
    saveOperation('merge', filename, format.toUpperCase(), result.blob.size, state.merge.length);
    toast(`Результат ${filename} подготовлен.`, 'success');
  } catch (error) {
    if (isAbortError(error)) toast('Объединение отменено.', 'warning');
    else toast(toUserMessage(error), 'error');
  } finally {
    $('mergeCancel').hidden = true;
    finishOperation('merge');
    window.setTimeout(() => resetProgress('merge'), 1200);
    renderMerge();
  }
}

export function initMerge(): void {
  setupDropzone('mergeDrop', 'mergeFiles', addMergeFiles);
  $('mergeClear').addEventListener('click', () => {
    if (isBusy() || state.mergePreparing) return;
    state.merge = [];
    state.mergeSkipped = [];
    state.mergeSkippedCount = 0;
    renderMerge();
  });
  $('mergeRun').addEventListener('click', () => void runMerge());
  $('mergeCancel').addEventListener('click', () => state.activeAbort?.abort());
  $('mergePrepareCancel').addEventListener('click', () => state.mergePrepareAbort?.abort());
  setupNamePreview('mergeOutputName', 'mergeOutputPreview', 'fileforge-merged', () => ($('mergeFormat') as HTMLSelectElement).value, ['mergeFormat']);
  renderMerge();
}
````

## `src/ui/operation.ts`

````
import { toast, setBusyStatus } from './dom';
import { state, type OperationKind } from './state';
import { hasActiveWork } from '../core/operation-state';

const previousDisabled = new WeakMap<HTMLButtonElement | HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement, boolean>();

function lockPanelControls(locked: boolean): void {
  const controls = document.querySelectorAll<HTMLButtonElement | HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement>(
    '.panel button:not([data-operation-cancel]), .panel input, .panel select, .panel textarea',
  );
  for (const control of controls) {
    if (locked) {
      if (!previousDisabled.has(control)) previousDisabled.set(control, control.disabled);
      control.disabled = true;
    } else {
      const wasDisabled = previousDisabled.get(control);
      if (wasDisabled !== undefined) control.disabled = wasDisabled;
      previousDisabled.delete(control);
    }
  }
}

export function beginOperation(kind: OperationKind): boolean {
  if (hasActiveWork(state)) {
    toast('Сначала дождись завершения текущей операции или отмени её.', 'warning');
    return false;
  }
  state.activeOperation = kind;
  setBusyStatus(kind);
  lockPanelControls(true);
  document.documentElement.dataset['operation'] = kind;
  return true;
}

export function finishOperation(kind: OperationKind): void {
  if (state.activeOperation !== kind) return;
  state.activeOperation = null;
  state.activeAbort = null;
  delete document.documentElement.dataset['operation'];
  lockPanelControls(false);
  setBusyStatus(null);
  window.dispatchEvent(new CustomEvent('fileforge:idle'));
}

export function isBusy(): boolean {
  return hasActiveWork(state);
}

export function cancelCurrentOperation(): void {
  state.activeAbort?.abort();
  state.imagePrepareAbort?.abort();
  state.mergePrepareAbort?.abort();
}
````

## `src/ui/state.ts`

````
import type { SelectedImage } from '../engines/images';
import type { ArchiveItem } from '../engines/archive';
import type { MergeInput } from '../engines/text';
import { loadHistory, type HistoryEntry } from '../core/history';

export type OperationKind = 'images' | 'archive' | 'text' | 'merge';

export interface AppState {
  images: SelectedImage[];
  archive: ArchiveItem[];
  archiveFolders: string[];
  merge: MergeInput[];
  mergeSkipped: Array<{ name: string; reason: string }>;
  mergeSkippedCount: number;
  history: HistoryEntry[];
  activeAbort: AbortController | null;
  activeOperation: OperationKind | null;
  imagePreparing: boolean;
  imagePrepareAbort: AbortController | null;
  mergePreparing: boolean;
  mergePrepareAbort: AbortController | null;
  theme: 'system' | 'dark' | 'light';
}

export const state: AppState = {
  images: [],
  archive: [],
  archiveFolders: [],
  merge: [],
  mergeSkipped: [],
  mergeSkippedCount: 0,
  history: loadHistory(),
  activeAbort: null,
  activeOperation: null,
  imagePreparing: false,
  imagePrepareAbort: null,
  mergePreparing: false,
  mergePrepareAbort: null,
  theme: 'system',
};
````

## `src/ui/tabs.ts`

````
export function setupTabs(): void {
  const tabs = Array.from(document.querySelectorAll<HTMLButtonElement>('.tab'));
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
      if (!['ArrowRight', 'ArrowLeft', 'Home', 'End'].includes(event.key)) return;
      event.preventDefault();
      const next = event.key === 'Home' ? 0 : event.key === 'End' ? tabs.length - 1
        : event.key === 'ArrowRight' ? (index + 1) % tabs.length : (index - 1 + tabs.length) % tabs.length;
      activate(tabs[next]!.dataset['tab'] ?? 'images', true);
    });
  });
}
````

## `src/ui/template.ts`

````
import { LIMITS } from '../core/config';
import { formatBytes } from '../core/validation';

/** Static application shell. User-controlled data is rendered with DOM APIs, never interpolated here. */
export const APP_TEMPLATE = `
  <a class="skip-link" href="#appMain">Перейти к инструментам</a>
  <div class="shell">
    <header class="topbar">
      <a class="brand" href="#top" aria-label="FileForge — начало">
        <span class="brand-mark" aria-hidden="true">F</span>
        <span>FileForge</span>
      </a>
      <div class="topbar-actions">
        <span class="privacy-chip"><span class="privacy-dot"></span>Обработка в браузере</span>
        <label class="theme-control"><span class="sr-only">Тема интерфейса</span><select id="themeSelect" aria-label="Тема интерфейса"><option value="system">Как на устройстве</option><option value="dark">Тёмная</option><option value="light">Светлая</option></select></label>
      </div>
    </header>

    <main id="appMain" tabindex="-1">
      <section class="intro" id="top">
        <p class="eyebrow">ЛОКАЛЬНЫЕ ИНСТРУМЕНТЫ</p>
        <h1>Работа с файлами — <span>без лишнего.</span></h1>
        <p class="intro-copy">Конвертируй изображения, сохраняй текст, собирай архивы и объединяй документы. Содержимое файлов обрабатывается в браузере и не загружается на сервер FileForge.</p>
      </section>

      <div class="task-status" id="globalTaskStatus" role="status" aria-live="polite" hidden>
        <span class="task-status-indicator" aria-hidden="true"></span>
        <span id="globalTaskStatusText">Выполняется операция…</span>
      </div>
      <nav class="tabs" role="tablist" aria-label="Инструменты" aria-orientation="horizontal">
        <button class="tab active" id="tab-images" data-tab="images" role="tab" aria-selected="true" aria-controls="panel-images">Изображения</button>
        <button class="tab" id="tab-text" data-tab="text" role="tab" aria-selected="false" aria-controls="panel-text" tabindex="-1">Текст в файл</button>
        <button class="tab" id="tab-archive" data-tab="archive" role="tab" aria-selected="false" aria-controls="panel-archive" tabindex="-1">Архиватор</button>
        <button class="tab" id="tab-merge" data-tab="merge" role="tab" aria-selected="false" aria-controls="panel-merge" tabindex="-1">Объединение</button>
      </nav>

      <section class="panel active" id="panel-images" role="tabpanel" aria-labelledby="tab-images" tabindex="0">
        <div class="panel-heading"><div><p class="eyebrow">01 / КОНВЕРТЕР</p><h2>Преобразование изображений</h2><p>Добавь изображения, выбери формат — остальные настройки можно не трогать.</p></div></div>
        <label class="dropzone" id="imageDrop" for="imageFiles">
          <input id="imageFiles" type="file" accept="image/png,image/jpeg,image/webp,image/gif,image/bmp,image/svg+xml,.png,.jpg,.jpeg,.webp,.gif,.bmp,.svg" multiple />
          <span class="drop-icon" aria-hidden="true">↥</span><strong>Перетащи изображения сюда</strong><span>или нажми, чтобы выбрать файлы</span>
          <small>PNG, JPG, WebP, GIF, BMP, SVG · до ${LIMITS.image.maxFiles} файлов · ${formatBytes(LIMITS.image.maxFileBytes)} на файл · ${formatBytes(LIMITS.image.maxTotalBytes)} суммарно · до ${LIMITS.image.maxPixels.toLocaleString('ru-RU')} пикселей на изображение</small>
        </label>
        <div class="section-row"><div><h3>Файлы</h3><p class="muted" id="imageCount">Пока ничего не добавлено</p></div><div class="inline-actions"><button class="text-button danger-text" id="imagePrepareCancel" type="button" hidden>Отменить проверку</button><button class="text-button" id="imageClear" type="button" disabled>Очистить</button></div></div>
        <div class="file-list" id="imageList" aria-live="polite"></div>
        <div class="notice result-notice" id="imageFailures" role="status" aria-live="polite" hidden></div>
        <div class="settings-card" id="imageSettings" hidden>
          <div class="field-grid">
            <label class="field"><span>Формат результата</span><select id="imageFormat"><option value="png">PNG</option><option value="jpeg">JPEG</option><option value="webp">WebP</option></select></label>
            <label class="field"><span>Имя ZIP-файла <em>необязательно</em></span><input id="imageOutputName" type="text" maxlength="140" placeholder="Оставь пустым — имя будет создано автоматически" autocomplete="off" aria-describedby="imageOutputPreview" />
              <small class="name-preview" id="imageOutputPreview">Имя будет подобрано автоматически.</small></label>
          </div>
          <details class="advanced" id="imageAdvanced"><summary>Дополнительные настройки</summary>
            <div class="advanced-content"><label class="field" id="qualityField"><span>Качество JPEG / WebP <output id="qualityValue">92%</output></span><input id="imageQuality" type="range" min="10" max="100" value="92" /></label>
            <p class="hint">PNG и WebP сохраняют прозрачность. Для JPEG прозрачные области заменяются белым цветом. Анимированные GIF/WebP преобразуются в статичное изображение одного кадра.</p></div>
          </details>
          <div class="action-row"><button class="primary-button" id="imageRun" type="button" disabled>Конвертировать и скачать ZIP</button><button class="secondary-button danger" id="imageCancel" type="button" data-operation-cancel hidden>Отменить</button></div>
          <div class="progress-wrap" id="imageProgress" hidden><div class="progress-head"><span id="imageProgressLabel">Подготовка…</span><span id="imageProgressValue">0%</span></div><div class="progress-track" role="progressbar" aria-label="Обработка изображений" aria-valuemin="0" aria-valuemax="100" aria-valuenow="0" id="imageProgressTrack"><div class="progress-bar" id="imageProgressBar"></div></div><p class="hint" id="imageProgressDetail" aria-live="polite"></p></div>
        </div>
      </section>

      <section class="panel" id="panel-text" role="tabpanel" aria-labelledby="tab-text" tabindex="0" hidden>
        <div class="panel-heading"><div><p class="eyebrow">02 / ТЕКСТ</p><h2>Текст в файл</h2><p>Введённое содержимое не дополняется датой, подписью FileForge или статистикой.</p></div></div>
        <label class="field editor-field"><span>Содержимое</span><textarea id="textInput" spellcheck="false" placeholder="Введи или вставь текст…" aria-describedby="textStats textLimitHint textFormatHint"></textarea></label>
        <div class="editor-meta"><span id="textStats">0 символов · 0 Б</span><button class="text-button" id="textClear" type="button">Очистить текст</button></div><p class="hint" id="textLimitHint">Лимит ввода: ${formatBytes(LIMITS.text.maxBytes)} UTF-8. Пустой файл разрешён.</p>
        <div class="settings-card">
          <div class="field-grid">
            <label class="field"><span>Формат</span><select id="textFormat"><option value="txt">TXT — исходный текст без изменений</option><option value="md">Markdown — исходный текст без изменений</option><option value="html">HTML — текст в простой странице</option><option value="json">JSON — строка JSON</option><option value="csv">CSV — одна ячейка с текстом</option><option value="xml">XML — содержимое элемента document</option></select></label>
            <label class="field"><span>Имя файла <em>необязательно</em></span><input id="textOutputName" type="text" maxlength="140" placeholder="Оставь пустым — имя будет создано автоматически" autocomplete="off" aria-describedby="textOutputPreview" />
              <small class="name-preview" id="textOutputPreview">Имя будет подобрано автоматически.</small></label>
          </div>
          <p class="hint" id="textFormatHint">TXT содержит ровно введённый текст, включая пробелы и переносы строк.</p>
          <div class="action-row"><button class="primary-button" id="textRun" type="button">Скачать TXT</button><button class="secondary-button danger" id="textCancel" type="button" data-operation-cancel hidden>Отменить</button></div>
          <div class="progress-wrap" id="textProgress" hidden><div class="progress-head"><span id="textProgressLabel">Создание файла…</span><span id="textProgressValue">…</span></div><div class="progress-track" role="progressbar" aria-label="Создание текстового файла" aria-valuemin="0" aria-valuemax="100" id="textProgressTrack"><div class="progress-bar indeterminate" id="textProgressBar"></div></div></div>
        </div>
      </section>

      <section class="panel" id="panel-archive" role="tabpanel" aria-labelledby="tab-archive" tabindex="0" hidden>
        <div class="panel-heading"><div><p class="eyebrow">03 / АРХИВ</p><h2>Создание ZIP-архива</h2><p>Добавь любые файлы, при необходимости разложи их по папкам.</p></div></div>
        <label class="dropzone" id="archiveDrop" for="archiveFiles"><input id="archiveFiles" type="file" multiple /><span class="drop-icon" aria-hidden="true">▤</span><strong>Перетащи файлы сюда</strong><span>или нажми, чтобы выбрать</span><small>До ${LIMITS.archive.maxFiles} файлов · ${formatBytes(LIMITS.archive.maxFileBytes)} на файл · ${formatBytes(LIMITS.archive.maxTotalBytes)} суммарно · итоговый ZIP до ${formatBytes(LIMITS.archive.maxOutputBytes)}</small></label>
        <div class="section-row"><div><h3>Содержимое архива</h3><p class="muted" id="archiveStats">Пока ничего не добавлено</p></div><div class="inline-actions"><button class="text-button" id="archiveSort" type="button" disabled>Автораскладка</button><button class="text-button danger-text" id="archiveClear" type="button" disabled>Очистить</button></div></div>
        <div class="archive-tools" id="archiveTools" hidden><form id="folderForm" class="folder-form"><label class="sr-only" for="folderName">Новая папка</label><input id="folderName" type="text" maxlength="40" placeholder="Название папки" /><button class="secondary-button" type="submit">Добавить папку</button></form><p class="hint">Папку можно назначить каждому файлу. Созданные пустые папки также попадут в ZIP.</p></div>
        <div class="file-list" id="archiveList" aria-live="polite"></div>
        <div class="settings-card" id="archiveSettings" hidden><label class="field"><span>Имя ZIP-файла <em>необязательно</em></span><input id="archiveOutputName" type="text" maxlength="140" placeholder="Оставь пустым — имя будет создано автоматически" autocomplete="off" aria-describedby="archiveOutputPreview" />
            <small class="name-preview" id="archiveOutputPreview">Имя будет подобрано автоматически.</small></label><div class="action-row"><button class="primary-button" id="archiveRun" type="button">Создать и скачать ZIP</button><button class="secondary-button danger" id="archiveCancel" type="button" data-operation-cancel hidden>Отменить</button></div><div class="progress-wrap" id="archiveProgress" hidden><div class="progress-head"><span id="archiveProgressLabel">Упаковка…</span><span id="archiveProgressValue">0%</span></div><div class="progress-track" role="progressbar" aria-label="Создание ZIP-архива" aria-valuemin="0" aria-valuemax="100" aria-valuenow="0" id="archiveProgressTrack"><div class="progress-bar" id="archiveProgressBar"></div></div></div></div>
      </section>

      <section class="panel" id="panel-merge" role="tabpanel" aria-labelledby="tab-merge" tabindex="0" hidden>
        <div class="panel-heading"><div><p class="eyebrow">04 / ОБЪЕДИНЕНИЕ</p><h2>Объединение текстовых файлов</h2><p>Добавляй отдельные документы или ZIP. Порядок файлов можно менять.</p></div></div>
        <label class="dropzone" id="mergeDrop" for="mergeFiles"><input id="mergeFiles" type="file" multiple accept=".txt,.md,.markdown,.js,.mjs,.cjs,.ts,.tsx,.jsx,.py,.html,.htm,.css,.scss,.json,.jsonl,.csv,.tsv,.xml,.sql,.sh,.bash,.yaml,.yml,.toml,.ini,.log,.rb,.go,.rs,.java,.php,.c,.cpp,.h,.hpp,.swift,.kt,.kts,.bat,.ps1,.conf,.env,.gitignore,.dockerfile,.makefile,.vue,.svelte,.graphql,.gql,.proto,.diff,.patch,.zip" /><span class="drop-icon" aria-hidden="true">⇄</span><strong>Перетащи текстовые файлы или ZIP</strong><span>или нажми, чтобы выбрать</span><small>До ${LIMITS.merge.maxFiles} файлов · суммарно до ${formatBytes(LIMITS.merge.maxTotalInputBytes)} · один ZIP до ${formatBytes(LIMITS.merge.maxZipBytes)} · одна запись до ${formatBytes(LIMITS.merge.maxEntryBytes)} · распакованный текст до ${formatBytes(LIMITS.merge.maxTotalUncompressedBytes)}</small></label>
        <div class="section-row"><div><h3>Порядок объединения</h3><p class="muted" id="mergeStats">Пока ничего не добавлено</p></div><div class="inline-actions"><button class="text-button danger-text" id="mergePrepareCancel" type="button" hidden>Отменить проверку</button><button class="text-button danger-text" id="mergeClear" type="button" disabled>Очистить</button></div></div>
        <div class="file-list" id="mergeList" aria-live="polite"></div>
        <div class="notice" id="mergeSkipped" role="status" aria-live="polite" hidden></div>
        <div class="settings-card" id="mergeSettings" hidden>
          <div class="field-grid"><label class="field"><span>Формат результата</span><select id="mergeFormat"><option value="txt">TXT</option><option value="md">Markdown</option><option value="html">HTML</option><option value="json">JSON</option></select></label><label class="field"><span>Имя файла <em>необязательно</em></span><input id="mergeOutputName" type="text" maxlength="140" placeholder="Оставь пустым — имя будет создано автоматически" autocomplete="off" aria-describedby="mergeOutputPreview" />
            <small class="name-preview" id="mergeOutputPreview">Имя будет подобрано автоматически.</small></label></div>
          <label class="check-field"><input id="mergeIncludeNames" type="checkbox" /><span>Добавлять имена исходных файлов в результат</span></label>
          <div class="action-row"><button class="primary-button" id="mergeRun" type="button">Объединить и скачать</button><button class="secondary-button danger" id="mergeCancel" type="button" data-operation-cancel hidden>Отменить</button></div>
          <div class="progress-wrap" id="mergeProgress" hidden><div class="progress-head"><span id="mergeProgressLabel">Объединение…</span><span id="mergeProgressValue">…</span></div><div class="progress-track" role="progressbar" aria-label="Объединение файлов" aria-valuemin="0" aria-valuemax="100" id="mergeProgressTrack"><div class="progress-bar indeterminate" id="mergeProgressBar"></div></div></div>
        </div>
      </section>

      <section class="history-section">
        <details id="historyDetails"><summary>Недавние операции <span class="muted" id="historyCount">0</span></summary><div class="history-toolbar"><p class="hint">История хранит только имена результатов, формат, размер и время. Содержимое файлов не сохраняется.</p><button class="text-button danger-text" id="historyClear" type="button">Очистить историю</button></div><div id="historyList" class="history-list"></div></details>
      </section>
    </main>
    <footer class="footer"><span>FileForge</span><span>Файлы остаются на устройстве</span></footer>
  </div>
  <div class="download-fallbacks" id="downloadFallbacks" role="region" aria-label="Последние файлы для скачивания" aria-live="polite"></div>
  <div class="toast-region" id="toastRegion" role="region" aria-label="Уведомления" aria-live="polite" aria-atomic="false"></div>
`;
````

## `src/ui/text-tab.ts`

````
import { LIMITS, type TextFormat } from '../core/config';
import { measureText, validateTextBytes, formatBytes } from '../core/validation';
import { downloadBlob } from '../core/download';
import { toUserMessage, isAbortError } from '../core/errors';
import { exportTextInWorker } from '../engines/background';
import { state } from './state';
import { $, getOutputName, setIndeterminateProgress, resetProgress, setupNamePreview, toast } from './dom';
import { beginOperation, finishOperation, isBusy } from './operation';
import { saveOperation } from './history-panel';

let textInfoTimer: number | null = null;
const TEXT_INFO_DEBOUNCE_MS = 220;

const TEXT_HINTS: Record<TextFormat, string> = {
  txt: 'TXT сохраняет только введённый текст: пробелы, пустые строки и переносы не удаляются.',
  md: 'Markdown сохраняет только введённый текст. Заголовки и метаданные не добавляются.',
  html: 'HTML содержит необходимую структуру страницы. Твой текст отображается как текст, а не исполняется как HTML.',
  json: 'JSON сохраняет всё содержимое как одну JSON-строку без дополнительных полей.',
  csv: 'Важно: Excel и другие табличные редакторы могут интерпретировать значения, начинающиеся с =, +, - или @, как формулы. FileForge сохраняет исходный текст без изменений и не добавляет защитный апостроф. Не открывай непроверенный CSV в табличном редакторе.',
  xml: 'XML помещает содержимое в корневой элемент document. Запрещённые XML 1.0 символы отклоняются, а не удаляются.',
};

function updateTextInfo(): void {
  if (textInfoTimer !== null) {
    window.clearTimeout(textInfoTimer);
    textInfoTimer = null;
  }
  const input = $('textInput') as HTMLTextAreaElement;
  const metrics = measureText(input.value);
  const overLimit = metrics.bytes > LIMITS.text.maxBytes;
  const invalidUnicode = !metrics.wellFormed;
  $('textStats').textContent = `${metrics.codePoints.toLocaleString('ru-RU')} символов · ${formatBytes(metrics.bytes)}`;
  const format = ($('textFormat') as HTMLSelectElement).value as TextFormat;
  const hint = $('textFormatHint');
  hint.textContent = invalidUnicode
    ? 'В тексте обнаружена некорректная Unicode-последовательность. FileForge не заменит её автоматически; исправь символ перед экспортом.'
    : TEXT_HINTS[format];
  hint.classList.toggle('hint-warning', format === 'csv' || invalidUnicode);
  hint.setAttribute('role', 'note');
  $('textRun').textContent = `Скачать ${format.toUpperCase()}`;
  $('textRun').toggleAttribute('disabled', overLimit || invalidUnicode || isBusy());
  input.setAttribute('aria-invalid', String(overLimit || invalidUnicode));
  if (overLimit) {
    $('textStats').textContent += ` · превышен лимит ${formatBytes(LIMITS.text.maxBytes)}`;
  } else if (invalidUnicode) {
    $('textStats').textContent += ' · некорректный Unicode';
  }
}

async function runTextExport(): Promise<void> {
  const text = ($('textInput') as HTMLTextAreaElement).value;
  try {
    validateTextBytes(text);
  } catch (error) {
    toast(toUserMessage(error), 'error');
    return;
  }
  if (!beginOperation('text')) return;
  const controller = new AbortController();
  state.activeAbort = controller;
  try {
    const format = ($('textFormat') as HTMLSelectElement).value as TextFormat;
    const filename = getOutputName('textOutputName', 'fileforge-text', format);
    $('textCancel').hidden = false;
    setIndeterminateProgress('text', 'Создание файла в фоновом потоке…');
    const result = await exportTextInWorker(text, format, controller.signal);
    if (!(result.blob instanceof Blob) || result.extension !== format || result.blob.type !== result.mime) {
      throw new Error('Фоновый обработчик вернул результат с некорректным типом или расширением.');
    }
    downloadBlob(result.blob, filename);
    saveOperation('text', filename, format.toUpperCase(), result.blob.size, 1);
    toast(`Файл ${filename} подготовлен.`, 'success');
  } catch (error) {
    if (isAbortError(error)) toast('Создание файла отменено.', 'warning');
    else toast(toUserMessage(error), 'error');
  } finally {
    $('textCancel').hidden = true;
    finishOperation('text');
    window.setTimeout(() => resetProgress('text'), 1200);
    updateTextInfo();
  }
}

function scheduleTextInfoUpdate(): void {
  if (textInfoTimer !== null) window.clearTimeout(textInfoTimer);
  textInfoTimer = window.setTimeout(() => {
    textInfoTimer = null;
    updateTextInfo();
  }, TEXT_INFO_DEBOUNCE_MS);
}

export function initText(): void {
  $('textInput').addEventListener('input', scheduleTextInfoUpdate);
  $('textFormat').addEventListener('change', updateTextInfo);
  $('textClear').addEventListener('click', () => {
    ($('textInput') as HTMLTextAreaElement).value = '';
    updateTextInfo();
  });
  $('textRun').addEventListener('click', () => void runTextExport());
  $('textCancel').addEventListener('click', () => state.activeAbort?.abort());
  setupNamePreview('textOutputName', 'textOutputPreview', 'fileforge-text', () => ($('textFormat') as HTMLSelectElement).value, ['textFormat']);
  updateTextInfo();
}
````

## `src/ui/theme.ts`

````
import { LIMITS } from '../core/config';
import { state } from './state';
import { $ } from './dom';

export function setupTheme(): void {
  let saved = 'system';
  try {
    saved = localStorage.getItem(LIMITS.preferences.storageKey) ?? 'system';
  } catch {
    // Storage is optional. The system theme remains the default.
  }
  state.theme = saved === 'light' || saved === 'dark' ? saved : 'system';
  const select = $('themeSelect') as HTMLSelectElement;
  select.value = state.theme;

  const media = window.matchMedia('(prefers-color-scheme: dark)');
  const applyTheme = () => {
    const effectiveTheme = state.theme === 'system' ? (media.matches ? 'dark' : 'light') : state.theme;
    document.documentElement.dataset['theme'] = effectiveTheme;
    document.querySelector('meta[name="theme-color"]')?.setAttribute('content', effectiveTheme === 'dark' ? '#17191d' : '#f3f4f1');
  };

  select.addEventListener('change', () => {
    state.theme = select.value === 'light' || select.value === 'dark' ? select.value : 'system';
    try {
      localStorage.setItem(LIMITS.preferences.storageKey, state.theme);
    } catch {
      // Storage is optional and must not block the interface.
    }
    applyTheme();
  });
  media.addEventListener('change', applyTheme);
  applyTheme();
}
````

## `src/workers/archive.worker.ts`

````
import { createArchive, type ArchiveItem } from '../engines/archive';

interface CreateRequest { id: string; type: 'create'; files: ArchiveItem[]; folders: string[] }
interface CancelRequest { id: string; type: 'cancel' }
type Request = CreateRequest | CancelRequest;

const controllers = new Map<string, AbortController>();
const workerScope = self as unknown as {
  postMessage(message: unknown): void;
  addEventListener(type: 'message', listener: (event: MessageEvent<Request>) => void): void;
};

workerScope.addEventListener('message', (event: MessageEvent<Request>) => {
  const request = event.data;
  if (request.type === 'cancel') {
    controllers.get(request.id)?.abort();
    return;
  }

  const controller = new AbortController();
  controllers.set(request.id, controller);
  void createArchive(request.files, request.folders, controller.signal, (progress) => {
    workerScope.postMessage({ id: request.id, type: 'progress', progress: progress.percent });
  }).then((blob) => {
    if (controller.signal.aborted) throw new DOMException('Операция отменена.', 'AbortError');
    workerScope.postMessage({ id: request.id, type: 'complete', result: blob });
  }).catch((error: unknown) => {
    const aborted = error instanceof DOMException && error.name === 'AbortError';
    workerScope.postMessage({
      id: request.id,
      type: aborted ? 'cancelled' : 'failure',
      message: error instanceof Error ? error.message : 'Неизвестная ошибка создания архива.',
    });
  }).finally(() => controllers.delete(request.id));
});
````

## `src/workers/export.worker.ts`

````
import type { MergeFormat, TextFormat } from '../core/config';
import { convertText, mergeTextFiles, type MergeInput } from '../engines/text';

interface TextRequest { id: string; type: 'text'; text: string; format: TextFormat }
interface MergeRequest { id: string; type: 'merge'; files: MergeInput[]; format: MergeFormat; includeNames: boolean }
interface CancelRequest { id: string; type: 'cancel' }
type Request = TextRequest | MergeRequest | CancelRequest;

const cancelled = new Set<string>();
const workerScope = self as unknown as {
  postMessage(message: unknown): void;
  addEventListener(type: 'message', listener: (event: MessageEvent<Request>) => void): void;
};

async function run(request: TextRequest | MergeRequest): Promise<void> {
  if (cancelled.has(request.id)) throw new DOMException('Операция отменена.', 'AbortError');
  const result = request.type === 'text'
    ? convertText(request.text, request.format)
    : mergeTextFiles(request.files, request.format, request.includeNames);
  if (cancelled.has(request.id)) throw new DOMException('Операция отменена.', 'AbortError');
  workerScope.postMessage({ id: request.id, type: 'complete', result });
}

workerScope.addEventListener('message', (event: MessageEvent<Request>) => {
  const request = event.data;
  if (request.type === 'cancel') {
    cancelled.add(request.id);
    return;
  }
  cancelled.delete(request.id);
  void run(request).catch((error: unknown) => {
    const aborted = error instanceof DOMException && error.name === 'AbortError';
    workerScope.postMessage({
      id: request.id,
      type: aborted ? 'cancelled' : 'failure',
      message: error instanceof Error ? error.message : 'Неизвестная ошибка обработки.',
    });
  }).finally(() => cancelled.delete(request.id));
});
````

## `src/workers/image.worker.ts`

````
import JSZip from 'jszip';
import { IMAGE_OUTPUTS, LIMITS } from '../core/config';
import { sanitizePathSegment } from '../core/file-names';

interface WorkerImageInput {
  id: string;
  name: string;
  blob: Blob;
}

interface ConvertMessage {
  type: 'convert';
  id: string;
  files: WorkerImageInput[];
  format: 'png' | 'jpeg' | 'webp';
  quality: number;
}

interface CancelMessage { type: 'cancel'; id: string }
type IncomingMessage = ConvertMessage | CancelMessage;

const cancelled = new Set<string>();
const scope = self as unknown as {
  postMessage(message: unknown): void;
  addEventListener(type: string, listener: (event: MessageEvent<IncomingMessage>) => void): void;
};

function uniqueName(requested: string, used: Set<string>): string {
  const dot = requested.lastIndexOf('.');
  const base = dot > 0 ? requested.slice(0, dot) : requested;
  const extension = dot > 0 ? requested.slice(dot) : '';
  let candidate = requested;
  let suffix = 1;
  while (used.has(candidate.toLocaleLowerCase('en-US'))) {
    candidate = `${base} (${suffix})${extension}`;
    suffix += 1;
  }
  used.add(candidate.toLocaleLowerCase('en-US'));
  return candidate;
}

function throwIfCancelled(id: string): void {
  if (cancelled.has(id)) throw new DOMException('Операция отменена.', 'AbortError');
}

async function convertOne(input: WorkerImageInput, format: ConvertMessage['format'], quality: number): Promise<{ blob: Blob; scaled: boolean }> {
  if (typeof createImageBitmap !== 'function' || typeof OffscreenCanvas === 'undefined') {
    throw new Error('Этот браузер не поддерживает безопасную обработку изображений в фоновом потоке. Обновите браузер.');
  }

  const bitmap = await createImageBitmap(input.blob);
  let canvas: OffscreenCanvas | undefined;
  try {
    const originalWidth = bitmap.width;
    const originalHeight = bitmap.height;
    if (!originalWidth || !originalHeight || !Number.isSafeInteger(originalWidth) || !Number.isSafeInteger(originalHeight)) {
      throw new Error(`Не удалось безопасно определить размеры изображения «${input.name}».`);
    }
    if (originalWidth > LIMITS.image.maxInputDimension
      || originalHeight > LIMITS.image.maxInputDimension
      || originalWidth * originalHeight > LIMITS.image.maxPixels) {
      throw new Error(`Изображение «${input.name}» превышает безопасный лимит декодирования.`);
    }

    const maxDimension = LIMITS.image.maxDimension;
    const maxPixels = LIMITS.image.maxPixels;
    const scale = Math.min(
      1,
      maxDimension / originalWidth,
      maxDimension / originalHeight,
      Math.sqrt(maxPixels / (originalWidth * originalHeight)),
    );
    const width = Math.max(1, Math.floor(originalWidth * scale));
    const height = Math.max(1, Math.floor(originalHeight * scale));
    canvas = new OffscreenCanvas(width, height);
    const context = canvas.getContext('2d', { alpha: format !== 'jpeg' });
    if (!context) throw new Error('Не удалось создать контекст Canvas.');
    if (format === 'jpeg') {
      context.fillStyle = '#ffffff';
      context.fillRect(0, 0, width, height);
    }
    context.imageSmoothingEnabled = true;
    context.imageSmoothingQuality = 'high';
    context.drawImage(bitmap, 0, 0, width, height);

    const expectedMime = format === 'jpeg' ? 'image/jpeg' : `image/${format}`;
    const result = await canvas.convertToBlob({ type: expectedMime, quality: format === 'png' ? undefined : quality });
    if (result.size === 0) throw new Error(`Кодировщик вернул пустой результат для «${input.name}».`);
    if (result.type !== expectedMime) {
      throw new Error(`Браузер не поддержал кодирование ${format.toUpperCase()}. Результат не сохранён.`);
    }
    return { blob: result, scaled: scale < 1 };
  } finally {
    bitmap.close();
    // Release the canvas backing store promptly instead of waiting for GC.
    if (canvas) {
      canvas.width = 0;
      canvas.height = 0;
    }
  }
}

async function run(message: ConvertMessage): Promise<void> {
  if (!Array.isArray(message.files) || message.files.length === 0 || message.files.length > LIMITS.image.maxFiles) {
    throw new Error(`Количество изображений должно быть от 1 до ${LIMITS.image.maxFiles}.`);
  }
  if (!IMAGE_OUTPUTS.includes(message.format)) throw new Error('Неподдерживаемый формат результата.');
  if (!Number.isFinite(message.quality) || message.quality < 0.1 || message.quality > 1) {
    throw new Error('Качество изображения должно находиться в диапазоне 10–100%.');
  }
  let sourceBytes = 0;
  for (const input of message.files) {
    if (!input || typeof input.name !== 'string' || !(input.blob instanceof Blob)
      || !Number.isSafeInteger(input.blob.size) || input.blob.size < 0
      || input.blob.size > LIMITS.image.maxFileBytes) {
      throw new Error('В фоновый обработчик передан некорректный файл.');
    }
    sourceBytes += input.blob.size;
    if (!Number.isSafeInteger(sourceBytes) || sourceBytes > LIMITS.image.maxTotalBytes) {
      throw new Error(`Суммарный размер исходных изображений превышает ${LIMITS.image.maxTotalBytes / 1024 / 1024} МБ.`);
    }
  }

  const zip = new JSZip();
  const usedNames = new Set<string>();
  const failures: Array<{ name: string; message: string }> = [];
  let completedBytes = 0;

  for (let index = 0; index < message.files.length; index += 1) {
    throwIfCancelled(message.id);
    const input = message.files[index]!;
    try {
      const converted = await convertOne(input, message.format, message.quality);
      const extension = message.format === 'jpeg' ? 'jpg' : message.format;
      if (converted.blob.size > LIMITS.image.maxOutputFileBytes) {
        throw new Error(`Результат «${input.name}» превышает лимит ${LIMITS.image.maxOutputFileBytes / 1024 / 1024} МБ на один файл.`);
      }
      if (completedBytes + converted.blob.size > LIMITS.image.maxOutputBytes) {
        throw new Error(`Суммарный размер результатов превысит лимит ${LIMITS.image.maxOutputBytes / 1024 / 1024} МБ. Сократи набор файлов или выбери другой формат.`);
      }
      const oldExtension = input.name.lastIndexOf('.') > 0 ? input.name.slice(input.name.lastIndexOf('.')) : '';
      const base = oldExtension ? input.name.slice(0, -oldExtension.length) : input.name;
      const safeBase = sanitizePathSegment(base, 'image').filename;
      const outputName = uniqueName(`${safeBase}.${extension}`, usedNames);
      zip.file(outputName, converted.blob, { date: new Date('1980-01-01T00:00:00.000Z') });
      completedBytes += converted.blob.size;
      scope.postMessage({
        type: 'progress', id: message.id, current: index + 1, total: message.files.length,
        outputBytes: completedBytes, scaled: converted.scaled, currentName: input.name,
      });
    } catch (error) {
      if (error instanceof DOMException && error.name === 'AbortError') throw error;
      failures.push({ name: input.name, message: error instanceof Error ? error.message : 'Неизвестная ошибка' });
      scope.postMessage({ type: 'item-error', id: message.id, name: input.name, message: failures.at(-1)!.message });
    }
  }

  throwIfCancelled(message.id);
  if (usedNames.size === 0) throw new Error('Ни одно изображение не удалось преобразовать. ZIP не создан.');

  const blob = await zip.generateAsync(
    { type: 'blob', compression: 'STORE', streamFiles: true, mimeType: 'application/zip' },
    (metadata) => {
      throwIfCancelled(message.id);
      scope.postMessage({ type: 'zip-progress', id: message.id, percent: metadata.percent });
    },
  );
  throwIfCancelled(message.id);
  if (blob.type !== 'application/zip' || blob.size > LIMITS.image.maxOutputBytes) {
    throw new Error('ZIP-результат не прошёл проверку типа или превысил лимит размера.');
  }
  scope.postMessage({ type: 'complete', id: message.id, blob, successes: usedNames.size, failures });
}

scope.addEventListener('message', (event: MessageEvent<IncomingMessage>) => {
  const message = event.data;
  if (message.type === 'cancel') {
    cancelled.add(message.id);
    return;
  }
  cancelled.delete(message.id);
  void run(message).catch((error: unknown) => {
    const aborted = error instanceof DOMException && error.name === 'AbortError';
    scope.postMessage({
      type: aborted ? 'cancelled' : 'failure',
      id: message.id,
      message: error instanceof Error ? error.message : 'Неизвестная ошибка обработки.',
    });
  }).finally(() => cancelled.delete(message.id));
});
````

## `src/workers/merge-import.worker.ts`

````
import { prepareMergeBatch } from '../engines/merge';
import type { MergePreparationResult } from '../engines/merge';

interface PrepareRequest {
  id: string;
  type: 'prepare';
  files: File[];
}
interface CancelRequest { id: string; type: 'cancel' }
type Request = PrepareRequest | CancelRequest;

const controllers = new Map<string, AbortController>();
const workerScope = self as unknown as {
  postMessage(message: unknown): void;
  addEventListener(type: 'message', listener: (event: MessageEvent<Request>) => void): void;
};

workerScope.addEventListener('message', (event: MessageEvent<Request>) => {
  const request = event.data;
  if (request.type === 'cancel') {
    controllers.get(request.id)?.abort();
    return;
  }

  const controller = new AbortController();
  controllers.set(request.id, controller);
  void prepareMergeBatch(request.files, controller.signal).then((result: MergePreparationResult) => {
    if (controller.signal.aborted) throw new DOMException('Операция отменена.', 'AbortError');
    workerScope.postMessage({ id: request.id, type: 'complete', result });
  }).catch((error: unknown) => {
    const aborted = error instanceof DOMException && error.name === 'AbortError';
    workerScope.postMessage({
      id: request.id,
      type: aborted ? 'cancelled' : 'failure',
      message: error instanceof Error ? error.message : 'Не удалось проверить файлы.',
    });
  }).finally(() => controllers.delete(request.id));
});
````

## `tests/archive.test.ts`

````
import { describe, expect, it } from 'vitest';
import JSZip from 'jszip';
import { autoSortFolder, createArchive, type ArchiveItem } from '../src/engines/archive';
import { LIMITS } from '../src/core/config';

function asItem(name: string, contents: string, folder = ''): ArchiveItem {
  const file = new File([contents], name, { type: 'text/plain' });
  return { id: `${folder}/${name}`, file, name, folder };
}

describe('ZIP creation', () => {
  it('sorts files using only their basename when parent folders contain dots', () => {
    expect(autoSortFolder('folder.with.dots/image.png')).toBe('Images');
    expect(autoSortFolder('folder.with.dots/Dockerfile')).toBe('Code');
    expect(autoSortFolder('folder.with.dots/Makefile')).toBe('Code');
  });

  it('creates a readable archive with file data and an explicit empty folder', async () => {
    const blob = await createArchive([asItem('note.txt', 'hello', 'Docs')], ['Docs', 'Empty'], new AbortController().signal, () => undefined);
    expect(blob.type).toBe('application/zip');
    const zip = await JSZip.loadAsync(blob, { checkCRC32: true });
    expect(await zip.file('Docs/note.txt')?.async('string')).toBe('hello');
    expect(zip.files['Empty/']?.dir).toBe(true);
  });

  it('creates distinct names for duplicate files in one folder', async () => {
    const blob = await createArchive([
      asItem('report.txt', 'one', 'Docs'),
      asItem('report.txt', 'two', 'Docs'),
    ], ['Docs'], new AbortController().signal, () => undefined);
    const zip = await JSZip.loadAsync(blob, { checkCRC32: true });
    expect(await zip.file('Docs/report.txt')?.async('string')).toBe('one');
    expect(await zip.file('Docs/report (1).txt')?.async('string')).toBe('two');
  });


  it('renames a root file that collides with an explicit directory', async () => {
    const blob = await createArchive(
      [asItem('Docs', 'root file'), { ...asItem('report.txt', 'nested file'), folder: 'Docs' }],
      ['Docs'],
      new AbortController().signal,
      () => undefined,
    );
    const zip = await JSZip.loadAsync(blob, { checkCRC32: true });
    expect(await zip.file('Docs (1)')?.async('string')).toBe('root file');
    expect(await zip.file('Docs/report.txt')?.async('string')).toBe('nested file');
  });

  it('creates unique paths for repeated files in different folders without collapsing directories', async () => {
    const blob = await createArchive(
      [
        { ...asItem('report.txt', 'one'), folder: 'Docs' },
        { ...asItem('report.txt', 'two'), folder: 'Images' },
      ],
      ['Docs', 'Images'],
      new AbortController().signal,
      () => undefined,
    );
    const zip = await JSZip.loadAsync(blob, { checkCRC32: true });
    expect(await zip.file('Docs/report.txt')?.async('string')).toBe('one');
    expect(await zip.file('Images/report.txt')?.async('string')).toBe('two');
  });

  it('uses deterministic ZIP timestamps', async () => {
    const blob = await createArchive([asItem('note.txt', 'hello')], [], new AbortController().signal, () => undefined);
    const zip = await JSZip.loadAsync(blob, { checkCRC32: true });
    expect(zip.file('note.txt')?.date.getFullYear()).toBe(1980);
  });

  it('stops when the user cancels after file staging and before compression', async () => {
    const controller = new AbortController();
    await expect(createArchive(
      [asItem('a.txt', 'one'), asItem('b.txt', 'two')],
      [],
      controller.signal,
      () => controller.abort(),
    )).rejects.toMatchObject({ name: 'AbortError' });
  });

  it('rejects an already-aborted operation before work starts', async () => {
    const controller = new AbortController();
    controller.abort();
    await expect(createArchive([asItem('a.txt', 'x')], [], controller.signal, () => undefined)).rejects.toMatchObject({ name: 'AbortError' });
  });

  it('rejects more than the allowed number of empty folders', async () => {
    const folders = Array.from({ length: LIMITS.archive.maxFolders + 1 }, (_, index) => `folder-${index}`);
    await expect(createArchive([asItem('a.txt', 'x')], folders, new AbortController().signal, () => undefined)).rejects.toThrow(new RegExp(`${LIMITS.archive.maxFolders} папок`, 'i'));
  });

  it('counts file-assigned folders together with explicitly created folders', async () => {
    const folders = Array.from({ length: LIMITS.archive.maxFolders }, (_, index) => `folder-${index}`);
    const item = { ...asItem('a.txt', 'x'), folder: 'auto-category' };
    await expect(createArchive([item], folders, new AbortController().signal, () => undefined))
      .rejects.toThrow(new RegExp(`${LIMITS.archive.maxFolders} уникальных папок`, 'i'));
  });

  it('rejects an empty archive request', async () => {
    await expect(createArchive([], [], new AbortController().signal, () => undefined)).rejects.toThrow(/добавь файлы/i);
  });
});
````

## `tests/config.test.ts`

````
import { describe, expect, it } from 'vitest';
import { LIMITS } from '../src/core/config';

describe('restored FileForge capacity profile', () => {
  it('restores the original image batch limits', () => {
    expect(LIMITS.image).toMatchObject({
      maxFiles: 150,
      maxFileBytes: 50 * 1024 * 1024,
      maxSvgBytes: 50 * 1024 * 1024,
      maxTotalBytes: 400 * 1024 * 1024,
      maxDimension: 8192,
      maxPixels: 8192 * 8192,
      maxInputDimension: 65_535,
      maxOutputFileBytes: 450 * 1024 * 1024,
    });
  });

  it('restores the original archive limits and permits header overhead', () => {
    expect(LIMITS.archive).toMatchObject({
      maxFiles: 150,
      maxFolders: 150,
      maxFileBytes: 50 * 1024 * 1024,
      maxTotalBytes: 400 * 1024 * 1024,
    });
    expect(LIMITS.archive.maxOutputBytes).toBeGreaterThan(LIMITS.archive.maxTotalBytes);
    // Creation and import share one folder limit; a future config edit must not
    // make the UI accept a structure that the importer later rejects.
    expect(LIMITS.archive.maxFolders).toBe(LIMITS.merge.maxFolders);
    expect(LIMITS.merge.maxFolders).toBe(150);
  });

  it('restores text and merge capacities from the original application', () => {
    expect(LIMITS.text.maxBytes).toBe(10 * 1024 * 1024);
    expect(LIMITS.text.maxOutputBytes).toBe(70 * 1024 * 1024);
    expect(LIMITS.merge.maxFiles).toBe(100);
    expect(LIMITS.merge.maxDirectFileBytes).toBe(50 * 1024 * 1024);
    expect(LIMITS.merge.maxZipBytes).toBe(100 * 1024 * 1024);
    expect(LIMITS.merge.maxEntryBytes).toBe(50 * 1024 * 1024);
    expect(LIMITS.merge.maxTotalInputBytes).toBe(400 * 1024 * 1024);
    expect(LIMITS.merge.maxTotalUncompressedBytes).toBe(400 * 1024 * 1024);
    expect(LIMITS.merge.maxOutputBytes).toBe(30 * 1024 * 1024);
  });

  it('keeps safety controls independent of the restored capacity values', () => {
    expect(LIMITS.merge.maxCompressionRatio).toBe(100);
    expect(LIMITS.history.maxItems).toBe(20);
    expect(LIMITS.history.maxSerializedChars).toBe(32 * 1024);
  });
});
````

## `tests/csp.test.ts`

````
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const indexHtml = readFileSync(new URL('../index.html', import.meta.url), 'utf8');
const viteConfig = readFileSync(new URL('../vite.config.ts', import.meta.url), 'utf8');
const csp = indexHtml.match(/http-equiv="Content-Security-Policy" content="([^"]+)"/i)?.[1] ?? '';
const directives = new Map(csp.split(';').map((entry) => {
  const [name, ...values] = entry.trim().split(/\s+/);
  return [name ?? '', values.join(' ')];
}));

describe('Content Security Policy', () => {
  it('keeps production network and Worker sources same-origin', () => {
    expect(directives.get('connect-src')).toBe("'self'");
    expect(directives.get('worker-src')).toBe("'self'");
    expect(directives.get('font-src')).toBe("'self'");
  });

  it('allows only local Blob previews, not arbitrary data images', () => {
    expect(directives.get('img-src')).toBe("'self' blob:");
  });

  it('prevents script execution, embedded objects and form submission', () => {
    expect(directives.get('script-src')).toBe("'self'");
    expect(directives.get('style-src')).toBe("'self' 'unsafe-inline'");
    expect(directives.get('manifest-src')).toBe("'self'");
    expect(directives.get('media-src')).toBe("'none'");
    expect(directives.get('object-src')).toBe("'none'");
    expect(directives.get('base-uri')).toBe("'none'");
    expect(directives.get('form-action')).toBe("'none'");
    expect(csp).not.toMatch(/unsafe-eval|data:|ws:/);
  });

  it('adds a loopback HMR WebSocket source only in Vite serve mode', () => {
    expect(viteConfig).toContain("apply: 'serve'");
    expect(viteConfig).toContain("connect-src 'self' ws://127.0.0.1:*");
  });

  it('does not claim to enforce a Permissions-Policy through unsupported meta http-equiv', () => {
    expect(indexHtml).not.toMatch(/http-equiv=["']Permissions-Policy["']/i);
  });
});
````

## `tests/file-names.test.ts`

````
import { createId } from '../src/core/ids';
import { describe, expect, it, vi } from 'vitest';
import { automaticBase, getFileExtension, normalizeOutputFilename, sanitizeArchivePath, sanitizePathSegment } from '../src/core/file-names';

describe('safe output names', () => {
  it('adds the chosen extension automatically', () => {
    expect(normalizeOutputFilename('мой отчёт', 'txt', 'fileforge-text').filename).toBe('мой отчёт.txt');
  });

  it('replaces a conflicting extension', () => {
    const result = normalizeOutputFilename('report.pdf', 'json', 'fallback');
    expect(result.filename).toBe('report.json');
    expect(result.warnings.join(' ')).toContain('Расширение заменено');
  });

  it('removes path separators and reserved Windows device names', () => {
    expect(sanitizePathSegment('../../CON', 'fallback').filename).not.toContain('/');
    expect(sanitizePathSegment('CON', 'fallback').filename).toBe('_CON');
  });

  it('keeps legitimate Unicode file names', () => {
    expect(normalizeOutputFilename('Мой файл 你好', 'md', 'fallback').filename).toBe('Мой файл 你好.md');
  });

  it('preserves version-like dotted names rather than mistaking them for extensions', () => {
    expect(normalizeOutputFilename('report.v2', 'zip', 'fallback').filename).toBe('report.v2.zip');
  });

  it('resolves extensions from the basename, not dots in parent folders', () => {
    expect(getFileExtension('folder.with.dots/notes.txt')).toBe('txt');
    expect(getFileExtension('folder.with.dots/Dockerfile')).toBe('dockerfile');
    expect(getFileExtension('folder.with.dots/Makefile')).toBe('makefile');
    expect(getFileExtension('.gitignore')).toBe('gitignore');
    expect(getFileExtension('folder/file')).toBe('file');
  });

  it('preserves legitimate dotfiles and normalizes decomposed Unicode', () => {
    expect(sanitizePathSegment('.gitignore').filename).toBe('.gitignore');
    expect(sanitizePathSegment('e\u0301').filename).toBe('é');
    expect(sanitizePathSegment('COM¹.txt').filename).toBe('_COM¹.txt');
  });

  it('creates stable timestamped automatic names', () => {
    const date = new Date(2026, 10, 24, 9, 8, 7, 6);
    expect(automaticBase('fileforge-text', date)).toBe('fileforge-text-20261124-090807-006');
  });

  it('rejects traversal paths in imported archives', () => {
    expect(() => sanitizeArchivePath('../secret.txt')).toThrow();
    expect(() => sanitizeArchivePath('/absolute.txt')).toThrow();
    expect(sanitizeArchivePath('folder/file.txt')).toBe('folder/file.txt');
    expect(sanitizeArchivePath('.gitignore')).toBe('.gitignore');
    expect(sanitizeArchivePath('folder/e\u0301.txt')).toBe('folder/é.txt');
  });
});


describe('createId', () => {
  it('creates distinct non-empty identifiers for bookkeeping', () => {
    const first = createId('test');
    const second = createId('test');
    expect(first.length).toBeGreaterThan(0);
    expect(second.length).toBeGreaterThan(0);
    expect(first).not.toBe(second);
  });

  it('uses a distinct documented fallback when crypto.randomUUID is unavailable', () => {
    vi.stubGlobal('crypto', undefined);
    try {
      const first = createId('fallback test');
      const second = createId('fallback test');
      expect(first).toMatch(/^fallbacktest-/);
      expect(second).not.toBe(first);
    } finally {
      vi.unstubAllGlobals();
    }
  });
});
````

## `tests/history.test.ts`

````
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { clearHistory, loadHistory, saveHistory } from '../src/core/history';
import { LIMITS } from '../src/core/config';

class MemoryStorage {
  private readonly data = new Map<string, string>();
  getItem(key: string): string | null { return this.data.get(key) ?? null; }
  setItem(key: string, value: string): void { this.data.set(key, value); }
  removeItem(key: string): void { this.data.delete(key); }
}

const storage = new MemoryStorage();

beforeEach(() => {
  vi.stubGlobal('localStorage', storage);
  storage.removeItem(LIMITS.history.storageKey);
});

describe('operation history', () => {
  it('stores metadata without file contents', () => {
    const result = saveHistory({ operation: 'text', filename: 'note.txt', format: 'TXT', bytes: 12, itemCount: 1 });
    expect(result).toHaveLength(1);
    expect(result[0]).toMatchObject({ filename: 'note.txt', format: 'TXT', bytes: 12, operation: 'text' });
    expect(JSON.stringify(result)).not.toContain('private document body');
  });

  it('keeps only the configured maximum number of items', () => {
    for (let index = 0; index < LIMITS.history.maxItems + 5; index += 1) {
      saveHistory({ operation: 'text', filename: `file-${index}.txt`, format: 'TXT', bytes: index });
    }
    expect(loadHistory()).toHaveLength(LIMITS.history.maxItems);
  });

  it('ignores malformed JSON and invalid records', () => {
    storage.setItem(LIMITS.history.storageKey, '{broken');
    expect(loadHistory()).toEqual([]);
    storage.setItem(LIMITS.history.storageKey, JSON.stringify([{ operation: 'image', filename: '', bytes: -1 }]));
    expect(loadHistory()).toEqual([]);
  });

  it('rejects oversized local history payloads before JSON parsing', () => {
    storage.setItem(LIMITS.history.storageKey, ' '.repeat(LIMITS.history.maxSerializedChars + 1));
    expect(loadHistory()).toEqual([]);
  });


  it('rejects malformed caller data without throwing or storing it', () => {
    expect(() => saveHistory(null as unknown as Parameters<typeof saveHistory>[0])).not.toThrow();
    expect(() => saveHistory({
      operation: 'text', filename: 'folder\\note.txt', format: 'TXT', bytes: 1,
    })).not.toThrow();
    expect(() => saveHistory({
      operation: 'text', filename: 'note.txt', format: '', bytes: 1,
    })).not.toThrow();
    expect(loadHistory()).toEqual([]);
  });

  it('rejects bidi controls and malformed unicode in stored filenames', () => {
    storage.setItem(LIMITS.history.storageKey, JSON.stringify([
      { id: '1', timestamp: Date.now(), operation: 'text', filename: 'safe\u202Etxt', format: 'TXT', bytes: 1 },
      { id: '2', timestamp: Date.now(), operation: 'text', filename: 'bad\uD800name.txt', format: 'TXT', bytes: 1 },
    ]));
    expect(loadHistory()).toEqual([]);
  });

  it('does not block file workflows when browser storage throws', () => {
    vi.stubGlobal('localStorage', {
      getItem() { throw new Error('storage blocked'); },
      setItem() { throw new Error('quota exceeded'); },
      removeItem() { throw new Error('storage blocked'); },
    });
    expect(loadHistory()).toEqual([]);
    expect(() => saveHistory({ operation: 'text', filename: 'note.txt', format: 'TXT', bytes: 1 })).not.toThrow();
    expect(() => clearHistory()).not.toThrow();
  });

  it('clears history safely', () => {
    saveHistory({ operation: 'archive', filename: 'backup.zip', format: 'ZIP', bytes: 1 });
    clearHistory();
    expect(loadHistory()).toEqual([]);
  });
});
````

## `tests/images.test.ts`

````
import { describe, expect, it } from 'vitest';
import { prepareImageFiles } from '../src/engines/images';
import { LIMITS } from '../src/core/config';
import { calculateCrc32 } from '../src/core/zip-security';
import { readImageDimensions } from '../src/core/validation';

function pngFile(name: string, marker: number): File {
  const bytes = new Uint8Array(34);
  bytes.set([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a], 0);
  const view = new DataView(bytes.buffer);
  view.setUint32(8, 13, false);
  bytes.set([0x49, 0x48, 0x44, 0x52], 12);
  view.setUint32(16, 2, false);
  view.setUint32(20, 2, false);
  bytes.set([8, 2, 0, 0, 0], 24);
  view.setUint32(29, calculateCrc32(bytes.subarray(12, 29)), false);
  bytes[33] = marker;
  return new File([bytes], name, { type: 'image/png' });
}

describe('image preparation and duplicate detection', () => {
  it('uses content hashes rather than equal names and sizes to detect duplicates', async () => {
    const first = pngFile('same.png', 1);
    const second = pngFile('same.png', 2);
    expect(first.size).toBe(second.size);
    const result = await prepareImageFiles([first, second], []);
    expect(result.accepted).toHaveLength(2);
    expect(result.rejected).toHaveLength(0);
  });

  it('rejects exact duplicate content even when filenames differ', async () => {
    const first = pngFile('one.png', 1);
    const second = new File([await first.arrayBuffer()], 'renamed.png', { type: 'image/png' });
    const result = await prepareImageFiles([first, second], []);
    expect(result.accepted).toHaveLength(1);
    expect(result.rejected[0]?.reason).toMatch(/уже добавлено/i);
  });

  it('aborts image preparation atomically when its signal is cancelled', async () => {
    const controller = new AbortController();
    controller.abort();
    await expect(prepareImageFiles([pngFile('cancel.png', 1)], [], controller.signal))
      .rejects.toMatchObject({ name: 'AbortError' });
  });

  it('rejects a PNG signature without a valid IHDR chunk before decode', async () => {
    const malformed = new Uint8Array(33);
    malformed.set([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
    const view = new DataView(malformed.buffer);
    view.setUint32(8, 13, false);
    malformed.set([0x49, 0x44, 0x41, 0x54], 12); // IDAT where IHDR is required.
    view.setUint32(16, 2, false);
    view.setUint32(20, 2, false);
    const file = new File([malformed], 'malformed.png', { type: 'image/png' });
    const result = await prepareImageFiles([file], []);
    expect(result.accepted).toHaveLength(0);
    expect(result.rejected[0]?.reason).toMatch(/IHDR/i);
  });

  it('rejects a PNG with a corrupted IHDR CRC before decoding', async () => {
    const source = new Uint8Array(await pngFile('crc.png', 1).arrayBuffer());
    source[29] = source[29]! ^ 0xff;
    const malformed = new File([source], 'crc.png', { type: 'image/png' });
    const result = await prepareImageFiles([malformed], []);
    expect(result.accepted).toHaveLength(0);
    expect(result.rejected[0]?.reason).toMatch(/контрольная сумма/i);
  });

  it('rejects a batch larger than the hard input count before iterating it', async () => {
    const files = Array.from({ length: LIMITS.image.maxFiles + 1 }, (_, index) => pngFile(`image-${index}.png`, index));
    await expect(prepareImageFiles(files, [])).rejects.toThrow(new RegExp(`не более ${LIMITS.image.maxFiles} изображений`, 'i'));
  });

  it('rejects a PNG payload with a JPEG extension before decoding', async () => {
    const source = pngFile('photo.jpg', 1);
    const result = await prepareImageFiles([source], []);
    expect(result.accepted).toHaveLength(0);
    expect(result.rejected[0]?.reason).toMatch(/не соответствует фактическому формату/i);
  });
});


describe('image header preflight', () => {
  function makeBmp(pixelOffset = 54): File {
    const bytes = new Uint8Array(58);
    bytes.set([0x42, 0x4d]);
    const view = new DataView(bytes.buffer);
    view.setUint32(2, bytes.byteLength, true);
    view.setUint32(10, pixelOffset, true);
    view.setUint32(14, 40, true);
    view.setInt32(18, 1, true);
    view.setInt32(22, 1, true);
    view.setUint16(26, 1, true);
    view.setUint16(28, 24, true);
    view.setUint32(34, 4, true);
    return new File([bytes], 'pixel.bmp', { type: 'image/bmp' });
  }

  function makeWebp(chunkSize = 10): File {
    const bytes = new Uint8Array(30);
    bytes.set([...Buffer.from('RIFF')], 0);
    bytes.set([...Buffer.from('WEBP')], 8);
    bytes.set([...Buffer.from('VP8X')], 12);
    const view = new DataView(bytes.buffer);
    view.setUint32(4, bytes.byteLength - 8, true);
    view.setUint32(16, chunkSize, true);
    return new File([bytes], 'pixel.webp', { type: 'image/webp' });
  }

  function makeJpeg(components = 1, segmentLength = 8 + components * 3): File {
    const bytes = new Uint8Array(4 + segmentLength + 2);
    bytes.set([0xff, 0xd8, 0xff, 0xc0]);
    const view = new DataView(bytes.buffer);
    view.setUint16(4, segmentLength, false);
    bytes[6] = 8;
    bytes[7] = 0;
    bytes[8] = 1;
    bytes[9] = 0;
    bytes[10] = 2;
    bytes[11] = components;
    bytes[bytes.length - 2] = 0xff;
    bytes[bytes.length - 1] = 0xd9;
    return new File([bytes], 'pixel.jpg', { type: 'image/jpeg' });
  }

  it('allows the full original 8,192 × 8,192 image canvas area during header preflight', async () => {
    const bytes = new Uint8Array(33);
    bytes.set([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a], 0);
    const view = new DataView(bytes.buffer);
    view.setUint32(8, 13, false);
    bytes.set([0x49, 0x48, 0x44, 0x52], 12);
    view.setUint32(16, 8192, false);
    view.setUint32(20, 8192, false);
    bytes.set([8, 2, 0, 0, 0], 24);
    view.setUint32(29, calculateCrc32(bytes.subarray(12, 29)), false);
    const image = new File([bytes], 'full-canvas.png', { type: 'image/png' });
    await expect(readImageDimensions(image, 'png')).resolves.toEqual({ width: 8192, height: 8192 });
  });

  it('continues to reject source images beyond the separate 65,535 px resource preflight guard', async () => {
    const bytes = new Uint8Array(33);
    bytes.set([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a], 0);
    const view = new DataView(bytes.buffer);
    view.setUint32(8, 13, false);
    bytes.set([0x49, 0x48, 0x44, 0x52], 12);
    view.setUint32(16, 65_536, false);
    view.setUint32(20, 1, false);
    bytes.set([8, 2, 0, 0, 0], 24);
    view.setUint32(29, calculateCrc32(bytes.subarray(12, 29)), false);
    const image = new File([bytes], 'over-dimension.png', { type: 'image/png' });
    await expect(readImageDimensions(image, 'png')).rejects.toThrow(/безопасный лимит декодирования/i);
  });

  it('accepts a bounded standard BMP header and a valid pixel offset', async () => {
    await expect(readImageDimensions(makeBmp(), 'bmp')).resolves.toEqual({ width: 1, height: 1 });
  });

  it('rejects a BMP pixel offset that points into the DIB header', async () => {
    await expect(readImageDimensions(makeBmp(53), 'bmp')).rejects.toThrow(/смещение пиксельных данных/i);
  });

  it('accepts a WebP VP8X chunk with its exact ten-byte header', async () => {
    await expect(readImageDimensions(makeWebp(), 'webp')).resolves.toEqual({ width: 1, height: 1 });
  });

  it('rejects a malformed WebP VP8X chunk size', async () => {
    await expect(readImageDimensions(makeWebp(9), 'webp')).rejects.toThrow(/VP8X/i);
  });

  it('accepts a structurally consistent JPEG SOF component table', async () => {
    await expect(readImageDimensions(makeJpeg(1), 'jpeg')).resolves.toEqual({ width: 2, height: 1 });
  });

  it('rejects a JPEG SOF component count inconsistent with its segment length', async () => {
    await expect(readImageDimensions(makeJpeg(2, 11), 'jpeg')).rejects.toThrow(/структура компонентов/i);
  });
});
````

## `tests/merge.test.ts`

````
import { describe, expect, it } from 'vitest';
import JSZip from 'jszip';
import { prepareMergeBatch, prepareMergeFiles } from '../src/engines/merge';
import { LIMITS } from '../src/core/config';

async function makeZip(entries: Array<{ name: string; data: string | Uint8Array }>): Promise<File> {
  const zip = new JSZip();
  for (const entry of entries) zip.file(entry.name, entry.data);
  const bytes = await zip.generateAsync({ type: 'arraybuffer', streamFiles: true, compression: 'DEFLATE' });
  return new File([bytes], 'input.zip', { type: 'application/zip' });
}

describe('ZIP text merge integration', () => {
  it('extracts supported UTF-8 text entries in archive order', async () => {
    const file = await makeZip([
      { name: 'first.txt', data: 'Первая строка' },
      { name: 'folder/second.md', data: '# Вторая строка' },
    ]);
    const result = await prepareMergeFiles([file], new AbortController().signal);
    expect(result.files.map((entry) => entry.name)).toEqual(['first.txt', 'folder/second.md']);
    expect(result.files.map((entry) => entry.content)).toEqual(['Первая строка', '# Вторая строка']);
  });

  it('recognizes supported extensionless filenames inside dotted ZIP folders', async () => {
    const file = await makeZip([
      { name: 'folder.with.dots/Dockerfile', data: 'FROM scratch' },
      { name: 'folder.with.dots/Makefile', data: 'all:' },
    ]);
    const result = await prepareMergeFiles([file], new AbortController().signal);
    expect(result.files.map((entry) => entry.name)).toEqual([
      'folder.with.dots/Dockerfile',
      'folder.with.dots/Makefile',
    ]);
    expect(result.skippedCount).toBe(0);
  });

  it('counts only supported text entries toward the merged-file limit', async () => {
    const directFiles = Array.from({ length: LIMITS.merge.maxFiles - 1 }, (_, index) =>
      new File([`content-${index}`], `direct-${index}.txt`, { type: 'text/plain' }),
    );
    const archive = await makeZip([
      { name: 'ignored.png', data: new Uint8Array([1, 2, 3]) },
      { name: 'included.txt', data: 'included' },
    ]);
    const zipFile = new File([archive], 'one.zip', { type: 'application/zip' });
    const result = await prepareMergeFiles([...directFiles, zipFile], new AbortController().signal);
    expect(result.files).toHaveLength(LIMITS.merge.maxFiles);
    expect(result.files.at(-1)?.name).toBe('included.txt');
    expect(result.skippedCount).toBe(1);
  });

  it('preserves a UTF-8 BOM in direct text files', async () => {
    const file = new File(['\uFEFFbody'], 'bom.txt', { type: 'text/plain' });
    const result = await prepareMergeFiles([file], new AbortController().signal);
    expect(result.files[0]?.content).toBe('\uFEFFbody');
  });

  it('preserves a UTF-8 BOM in text entries imported from ZIP', async () => {
    const file = await makeZip([{ name: 'bom.txt', data: '\uFEFFbody' }]);
    const result = await prepareMergeFiles([file], new AbortController().signal);
    expect(result.files[0]?.content).toBe('\uFEFFbody');
  });

  it('preserves dotfiles and normalizes decomposed Unicode ZIP names', async () => {
    const file = await makeZip([
      { name: '.gitignore', data: '*.log' },
      { name: 'folder/e\u0301.txt', data: 'unicode name' },
    ]);
    const result = await prepareMergeFiles([file], new AbortController().signal);
    expect(result.files.map((entry) => entry.name)).toEqual(['.gitignore', 'folder/é.txt']);
  });

  it('rejects a batch whose compressed input bytes exceed the aggregate limit before reading archives', async () => {
    const makeLargeInput = (name: string, size: number) => ({
      name,
      size,
      arrayBuffer: async () => { throw new Error('must not read an over-limit input'); },
    }) as unknown as File;
    const first = makeLargeInput('first.zip', LIMITS.merge.maxTotalInputBytes);
    const second = makeLargeInput('second.zip', 1);
    await expect(prepareMergeBatch([first, second], new AbortController().signal))
      .rejects.toThrow(/суммарный размер выбранных исходных файлов/i);
  });

  it('caps skipped-entry details while preserving the exact total skip count', async () => {
    const makeUnsupportedZip = (prefix: string) => makeZip(
      [
        ...Array.from({ length: 49 }, (_, index) => ({
          name: `${prefix}/image-${index}.png`,
          data: new Uint8Array([1, 2, 3]),
        })),
        { name: `${prefix}/keep.txt`, data: 'kept' },
      ],
    );
    const files = [
      await makeUnsupportedZip('one'),
      await makeUnsupportedZip('two'),
      await makeUnsupportedZip('three'),
      new File(['extra'], 'extra.txt', { type: 'text/plain' }),
    ];
    const result = await prepareMergeBatch(files, new AbortController().signal);
    expect(result.files.map((item) => item.name)).toEqual(['one/keep.txt', 'two/keep.txt', 'three/keep.txt', 'extra.txt']);
    expect(result.skippedCount).toBe(147);
    expect(result.skipped).toHaveLength(LIMITS.merge.maxSkippedDetails);
  });

  it('rejects the ZIP as a whole when a later text entry contains invalid UTF-8', async () => {
    const file = await makeZip([
      { name: 'first.txt', data: 'valid text' },
      { name: 'second.txt', data: new Uint8Array([0xff, 0xfe, 0xfd]) },
    ]);
    await expect(prepareMergeFiles([file], new AbortController().signal)).rejects.toThrow(/ZIP отклонён|UTF-8/i);
  });

  it('reports unsupported entries without extracting them', async () => {
    const file = await makeZip([
      { name: 'note.txt', data: 'text' },
      { name: 'image.png', data: new Uint8Array([1, 2, 3, 4]) },
    ]);
    const result = await prepareMergeFiles([file], new AbortController().signal);
    expect(result.files).toHaveLength(1);
    expect(result.skipped).toHaveLength(1);
    expect(result.skipped[0]?.name).toContain('image.png');
  });
});
````

## `tests/operation-state.test.ts`

````
import { describe, expect, it } from 'vitest';
import { hasActiveWork } from '../src/core/operation-state';

describe('global operation activity', () => {
  it('is idle only when no operation or preparation is running', () => {
    expect(hasActiveWork({ activeOperation: null, imagePreparing: false, mergePreparing: false })).toBe(false);
  });

  it('blocks a new operation while an image batch is being prepared', () => {
    expect(hasActiveWork({ activeOperation: null, imagePreparing: true, mergePreparing: false })).toBe(true);
  });

  it('blocks a new operation while a merge or ZIP batch is being prepared', () => {
    expect(hasActiveWork({ activeOperation: null, imagePreparing: false, mergePreparing: true })).toBe(true);
  });

  it('blocks a new preparation while another major operation is running', () => {
    expect(hasActiveWork({ activeOperation: 'archive', imagePreparing: false, mergePreparing: false })).toBe(true);
  });
});
````

## `tests/text.test.ts`

````
import { describe, expect, it } from 'vitest';
import { LIMITS } from '../src/core/config';
import { convertText, mergeTextFiles } from '../src/engines/text';

describe('text export', () => {
  const source = 'Привет.\n  Мир <script>alert(1)</script>\n';

  it('exports TXT byte-for-byte as the original string in UTF-8', async () => {
    const result = convertText(source, 'txt');
    expect(result.extension).toBe('txt');
    expect(await result.blob.text()).toBe(source);
  });

  it('exports Markdown without generated metadata', async () => {
    const result = convertText(source, 'md');
    expect(await result.blob.text()).toBe(source);
    expect(await result.blob.text()).not.toContain('FileForge');
    expect(await result.blob.text()).not.toContain('Создано');
  });

  it('escapes markup in HTML without adding visible headings or dates', async () => {
    const result = convertText(source, 'html');
    const html = await result.blob.text();
    expect(html).toContain('&lt;script&gt;');
    expect(html).not.toContain('<script>');
    expect(html).not.toContain('Создано в FileForge');
    expect(html).not.toContain('<h1>');
  });

  it('encodes the exact source as a JSON string, not as metadata fields', async () => {
    const result = convertText(source, 'json');
    expect(JSON.parse(await result.blob.text())).toBe(source);
  });

  it('writes CSV as a single correctly escaped field without mutating formula-like source text', async () => {
    const value = '=HYPERLINK(\"https://example.invalid\",\"open\")';
    const result = convertText(value, 'csv');
    expect(await result.blob.text()).toBe(`\"${value}\"`);
  });

  it('rejects XML-forbidden control characters instead of deleting them', () => {
    expect(() => convertText('hello\u0000world', 'xml')).toThrow();
  });

  it('rejects unpaired UTF-16 surrogates instead of silently replacing them', () => {
    expect(() => convertText('before\uD800after', 'txt')).toThrow(/Unicode-последовательность/i);
  });

  it('accepts the full 10 MiB source when JSON escaping expands it but remains within the output budget', () => {
    const controlHeavyText = '\u0000'.repeat(10 * 1024 * 1024);
    const result = convertText(controlHeavyText, 'json');
    expect(result.blob.size).toBeGreaterThan(50 * 1024 * 1024);
    expect(result.blob.size).toBeLessThanOrEqual(70 * 1024 * 1024);
  });

  it('accepts the full 10 MiB source when HTML escaping expands it but remains within the output budget', () => {
    const quoteHeavyText = '"'.repeat(10 * 1024 * 1024);
    const result = convertText(quoteHeavyText, 'html');
    expect(result.blob.size).toBeGreaterThan(50 * 1024 * 1024);
    expect(result.blob.size).toBeLessThanOrEqual(70 * 1024 * 1024);
  });

  it('escapes source filenames in generated Markdown headings', async () => {
    const result = mergeTextFiles([{ name: '# <script>.txt', content: 'safe', size: 4 }], 'md', true);
    const output = await result.blob.text();
    expect(output).not.toContain('## # <script>');
    expect(output).toContain('\\#');
  });

  it('omits source names from merged JSON unless the user enables the option', async () => {
    const files = [
      { name: 'a.txt', content: 'alpha', size: 5 },
      { name: 'b.txt', content: 'beta', size: 4 },
    ];
    const withoutNames = mergeTextFiles(files, 'json', false);
    expect(JSON.parse(await withoutNames.blob.text())).toEqual(['alpha', 'beta']);
    const withNames = mergeTextFiles(files, 'json', true);
    expect(JSON.parse(await withNames.blob.text())).toEqual([
      { name: 'a.txt', content: 'alpha' },
      { name: 'b.txt', content: 'beta' },
    ]);
  });

  it('rejects JSON expansion over the merge output budget before building the result', () => {
    const controlHeavyText = '\u0000'.repeat(5_500_000);
    expect(() => mergeTextFiles([{ name: 'large.txt', content: controlHeavyText, size: controlHeavyText.length }], 'json', false))
      .toThrow(/лимит результата 30 МБ/i);
  });


  it('rejects a non-string runtime text payload before measuring it', () => {
    expect(() => convertText({ value: 'not text' } as never, 'txt')).toThrow(/текстовой строкой/i);
  });

  it('rejects an unsupported runtime text format instead of returning an invalid result', () => {
    expect(() => convertText('safe text', 'pdf' as never)).toThrow(/неподдерживаемый формат/i);
  });

  it('rejects an unsupported runtime merge format instead of creating an undefined Blob', () => {
    expect(() => mergeTextFiles([{ name: 'a.txt', content: 'safe', size: 4 }], 'pdf' as never, false))
      .toThrow(/неподдерживаемый формат/i);
  });

  it('enforces merge limits again inside the export engine', () => {
    const files = Array.from({ length: 101 }, (_, index) => ({
      name: `${index}.txt`, content: 'x', size: 1,
    }));
    expect(() => mergeTextFiles(files, 'txt', false)).toThrow(new RegExp(`не более ${LIMITS.merge.maxFiles}`, 'i'));
  });

  it('rejects inconsistent merge metadata instead of trusting a supplied size', () => {
    expect(() => mergeTextFiles([{ name: 'a.txt', content: 'actual', size: 1 }], 'txt', false))
      .toThrow(/не совпадает с фактическим содержимым/i);
  });

  it('merges files without generated FileForge metadata', async () => {
    const result = mergeTextFiles([
      { name: 'a.txt', content: 'alpha', size: 5 },
      { name: 'b.txt', content: 'beta', size: 4 },
    ], 'txt', false);
    const output = await result.blob.text();
    expect(output).toBe('alpha\n\nbeta');
    expect(output).not.toContain('FileForge');
  });
});
````

## `tests/validation.test.ts`

````
import { describe, expect, it } from 'vitest';
import { measureText, validateBatch, validateFileName, validateFileSize, validateTextBytes, validateImageInputType } from '../src/core/validation';

describe('input validation', () => {
  it('accepts a well-formed Unicode filename', () => {
    const file = new File(['x'], 'Отчёт 你好.txt');
    expect(() => validateFileName(file)).not.toThrow();
  });

  it('rejects control characters in filenames', () => {
    const file = new File(['x'], 'bad\nname.txt');
    expect(() => validateFileName(file)).toThrow();
  });

  it('rejects bidirectional control characters in input filenames', () => {
    expect(() => validateFileName(new File(['x'], 'report\u202Etxt.exe'))).toThrow();
  });

  it('rejects an individual file over its byte limit', () => {
    const file = new File(['12345'], 'five.txt');
    expect(() => validateFileSize(file, 4)).toThrow(/превышает лимит/i);
  });


  it('rejects non-finite or unsafe file sizes from hostile File-like objects', () => {
    const invalid = { name: 'bad.txt', size: Number.POSITIVE_INFINITY } as File;
    expect(() => validateFileSize(invalid, 100)).toThrow(/не удалось определить размер/i);
  });

  it('checks both count and aggregate file limits', () => {
    const files = [new File(['123'], 'a.txt'), new File(['45'], 'b.txt')];
    expect(() => validateBatch(files, 1, 10, 10)).toThrow(/не более 1/i);
    expect(() => validateBatch(files, 2, 10, 4)).toThrow(/общий размер/i);
  });

  it('rejects a PNG payload disguised with a JPG extension', () => {
    const file = new File(['not a real image'], 'photo.jpg');
    expect(() => validateImageInputType('png', file)).toThrow(/не соответствует фактическому формату/i);
  });

  it('measures UTF-8 bytes and Unicode code points without changing the source', () => {
    expect(measureText('Aé😀')).toEqual({ bytes: 7, codePoints: 3, wellFormed: true });
    expect(measureText('x\uD800')).toEqual({ bytes: 4, codePoints: 2, wellFormed: false });
  });

  it('rejects path separators in incoming filenames', () => {
    expect(() => validateFileName(new File(['x'], 'folder\\note.txt'))).toThrow();
  });

  it('rejects malformed UTF-16 instead of exporting a replacement character', () => {
    expect(() => validateTextBytes('x\uD800y')).toThrow(/Unicode-последовательность/i);
  });
});
````

## `tests/zip-security.test.ts`

````
import { describe, expect, it } from 'vitest';
import { LIMITS } from '../src/core/config';
import {
  calculateCrc32,
  extractZipEntryBounded,
  inspectZipCentralDirectory,
} from '../src/core/zip-security';

interface ZipFixtureEntry {
  name: string;
  data?: Uint8Array;
  method?: 0 | 8;
  descriptor?: 'signed' | 'unsigned';
  declaredSize?: number;
  declaredCrc?: number;
  directory?: boolean;
}

async function deflateRaw(input: Uint8Array): Promise<Uint8Array> {
  const stream = new CompressionStream('deflate-raw');
  const writer = stream.writable.getWriter();
  await writer.write(input);
  await writer.close();
  return new Uint8Array(await new Response(stream.readable).arrayBuffer());
}

function concat(parts: Uint8Array[]): Uint8Array {
  const total = parts.reduce((sum, part) => sum + part.byteLength, 0);
  const result = new Uint8Array(total);
  let offset = 0;
  for (const part of parts) {
    result.set(part, offset);
    offset += part.byteLength;
  }
  return result;
}

async function makeZip(fixtures: ZipFixtureEntry[]): Promise<ArrayBuffer> {
  const encoder = new TextEncoder();
  const localParts: Uint8Array[] = [];
  const centralParts: Uint8Array[] = [];
  let localOffset = 0;

  for (const fixture of fixtures) {
    const name = encoder.encode(fixture.name);
    const plain = fixture.directory ? new Uint8Array() : fixture.data ?? encoder.encode('hello');
    const method = fixture.directory ? 0 : fixture.method ?? 0;
    const compressed = method === 8 ? await deflateRaw(plain) : plain;
    const actualCrc = calculateCrc32(plain);
    const declaredCrc = fixture.declaredCrc ?? actualCrc;
    const declaredSize = fixture.declaredSize ?? plain.byteLength;
    const descriptor = fixture.descriptor;
    const flags = 0x0800 | (descriptor ? 0x0008 : 0);
    const descriptorBytes = descriptor ? (descriptor === 'signed' ? 16 : 12) : 0;

    const local = new Uint8Array(30 + name.length + compressed.length + descriptorBytes);
    const localView = new DataView(local.buffer);
    localView.setUint32(0, 0x04034b50, true);
    localView.setUint16(4, 20, true);
    localView.setUint16(6, flags, true);
    localView.setUint16(8, method, true);
    localView.setUint32(14, descriptor ? 0 : declaredCrc, true);
    localView.setUint32(18, descriptor ? 0 : compressed.length, true);
    localView.setUint32(22, descriptor ? 0 : declaredSize, true);
    localView.setUint16(26, name.length, true);
    localView.setUint16(28, 0, true);
    local.set(name, 30);
    local.set(compressed, 30 + name.length);
    if (descriptor) {
      const offset = 30 + name.length + compressed.length;
      let pointer = offset;
      if (descriptor === 'signed') {
        localView.setUint32(pointer, 0x08074b50, true);
        pointer += 4;
      }
      localView.setUint32(pointer, declaredCrc, true);
      localView.setUint32(pointer + 4, compressed.length, true);
      localView.setUint32(pointer + 8, declaredSize, true);
    }
    localParts.push(local);

    const central = new Uint8Array(46 + name.length);
    const centralView = new DataView(central.buffer);
    centralView.setUint32(0, 0x02014b50, true);
    centralView.setUint16(4, 20, true);
    centralView.setUint16(6, 20, true);
    centralView.setUint16(8, flags, true);
    centralView.setUint16(10, method, true);
    centralView.setUint32(16, declaredCrc, true);
    centralView.setUint32(20, compressed.length, true);
    centralView.setUint32(24, declaredSize, true);
    centralView.setUint16(28, name.length, true);
    centralView.setUint16(30, 0, true);
    centralView.setUint16(32, 0, true);
    centralView.setUint16(34, 0, true);
    centralView.setUint32(38, fixture.directory ? 0x10 : 0, true);
    centralView.setUint32(42, localOffset, true);
    central.set(name, 46);
    centralParts.push(central);
    localOffset += local.length;
  }

  const locals = concat(localParts);
  const central = concat(centralParts);
  const eocd = new Uint8Array(22);
  const eocdView = new DataView(eocd.buffer);
  eocdView.setUint32(0, 0x06054b50, true);
  eocdView.setUint16(8, fixtures.length, true);
  eocdView.setUint16(10, fixtures.length, true);
  eocdView.setUint32(12, central.length, true);
  eocdView.setUint32(16, locals.length, true);
  return concat([locals, central, eocd]).buffer;
}

describe('ZIP central directory preflight and bounded extraction', () => {
  it('accepts and extracts a stored UTF-8 archive with a valid CRC32', async () => {
    const archive = await makeZip([{ name: 'note.txt', data: new TextEncoder().encode('hello') }]);
    const [entry] = inspectZipCentralDirectory(archive);
    expect(entry).toMatchObject({ name: 'note.txt', compressedSize: 5, uncompressedSize: 5, isDirectory: false });
    const result = await extractZipEntryBounded(archive, entry!, 1024);
    expect(new TextDecoder().decode(result)).toBe('hello');
  });

  it('extracts an actual DEFLATE-compressed entry', async () => {
    const text = 'DEFLATE browser archive '.repeat(200);
    const archive = await makeZip([{ name: 'compressed.txt', data: new TextEncoder().encode(text), method: 8 }]);
    const [entry] = inspectZipCentralDirectory(archive);
    expect(entry!.compressionMethod).toBe(8);
    const result = await extractZipEntryBounded(archive, entry!, 20_000);
    expect(new TextDecoder().decode(result)).toBe(text);
  });

  it('rejects actual decompressed output that exceeds the declared size', async () => {
    const plain = new TextEncoder().encode('x'.repeat(10_000));
    const archive = await makeZip([{ name: 'dishonest.txt', data: plain, method: 8, declaredSize: 10 }]);
    const [entry] = inspectZipCentralDirectory(archive);
    await expect(extractZipEntryBounded(archive, entry!, 20_000)).rejects.toThrow(/фактический|распакованный размер/i);
  });

  it('rejects a STORE size mismatch during preflight, before extraction can copy data', async () => {
    const archive = await makeZip([{
      name: 'dishonest-stored.txt',
      data: new TextEncoder().encode('payload'),
      method: 0,
      declaredSize: 0,
    }]);
    expect(() => inspectZipCentralDirectory(archive)).toThrow(/размер несжатой ZIP-записи/i);
  });


  it('rejects forged STORE metadata before allocating the claimed compressed copy', async () => {
    const archive = new ArrayBuffer(8);
    const forgedEntry = {
      name: 'dishonest.bin',
      compressedSize: LIMITS.merge.maxZipBytes,
      uncompressedSize: 0,
      isDirectory: false,
      compressionMethod: 0,
      crc32: 0,
      dataOffset: 0,
    };
    await expect(extractZipEntryBounded(archive, forgedEntry, 0))
      .rejects.toThrow(/размер несжатой записи.*некорректен/i);
  });

  it('accepts signed and unsigned data descriptors', async () => {
    for (const descriptor of ['signed', 'unsigned'] as const) {
      const archive = await makeZip([{ name: `${descriptor}.txt`, data: new TextEncoder().encode('hello'), descriptor }]);
      const [entry] = inspectZipCentralDirectory(archive);
      const result = await extractZipEntryBounded(archive, entry!, 1024);
      expect(new TextDecoder().decode(result)).toBe('hello');
    }
  });

  it('rejects directory records with non-zero CRC', async () => {
    const archive = await makeZip([{ name: 'folder/', directory: true, declaredCrc: 1 }]);
    expect(() => inspectZipCentralDirectory(archive))
      .toThrow(/папки.*некорректный размер, CRC или метод сжатия/i);
  });

  it('rejects forged directory metadata passed directly to the bounded extractor', async () => {
    const forgedDirectory = {
      name: 'folder/',
      compressedSize: 0,
      uncompressedSize: 0,
      isDirectory: true,
      compressionMethod: 0,
      crc32: 1,
      dataOffset: 0,
    };
    await expect(extractZipEntryBounded(new ArrayBuffer(0), forgedDirectory, 0))
      .rejects.toThrow(/папки.*некорректный размер, CRC или метод сжатия/i);
  });

  it('rejects path traversal and absolute paths', async () => {
    for (const name of ['../note.txt', '/absolute.txt', 'C:/absolute.txt']) {
      await expect(Promise.resolve().then(async () => inspectZipCentralDirectory(await makeZip([{ name }])))).rejects.toThrow();
    }
  });

  it('rejects more than the configured number of explicit directory entries', async () => {
    const archive = await makeZip(Array.from({ length: LIMITS.merge.maxFolders + 1 }, (_, index) => ({
      name: `folder-${index}/`,
      directory: true,
    })));
    expect(() => inspectZipCentralDirectory(archive)).toThrow(new RegExp(`более ${LIMITS.merge.maxFolders} записей папок`, 'i'));
  });

  it('accepts exactly the configured number of explicit directory entries', async () => {
    const archive = await makeZip(Array.from({ length: LIMITS.merge.maxFolders }, (_, index) => ({
      name: `folder-${index}/`,
      directory: true,
    })));
    const entries = inspectZipCentralDirectory(archive);
    expect(entries).toHaveLength(LIMITS.merge.maxFolders);
    expect(entries.every((entry) => entry.isDirectory)).toBe(true);
  });

  it('rejects the first file entry above the configured merge count', async () => {
    const archive = await makeZip(Array.from({ length: LIMITS.merge.maxFiles + 1 }, (_, index) => ({
      name: `file-${index}.txt`,
      data: new Uint8Array([index & 0xff]),
    })));
    expect(() => inspectZipCentralDirectory(archive)).toThrow(new RegExp(`более ${LIMITS.merge.maxFiles} файлов`, 'i'));
  });

  it('rejects duplicate and case-colliding paths', async () => {
    const archive = await makeZip([{ name: 'note.txt' }, { name: 'NOTE.TXT' }]);
    expect(() => inspectZipCentralDirectory(archive)).toThrow(/повторяется путь/i);
  });

  it('rejects file-first ancestor collisions', async () => {
    const archive = await makeZip([{ name: 'folder/child.txt' }, { name: 'folder' }]);
    expect(() => inspectZipCentralDirectory(archive)).toThrow(/конфликт|используется как файл и папка/i);
  });

  it('allows an explicit directory entry together with its children in either order', async () => {
    const first = await makeZip([{ name: 'folder/child.txt' }, { name: 'folder/', directory: true }]);
    const second = await makeZip([{ name: 'folder/', directory: true }, { name: 'folder/child.txt' }]);
    expect(inspectZipCentralDirectory(first)).toHaveLength(2);
    expect(inspectZipCentralDirectory(second)).toHaveLength(2);
  });

  it('rejects suspicious declared compression ratios before extraction', async () => {
    const archive = await makeZip([{ name: 'bomb.txt', data: new TextEncoder().encode('x'.repeat(20_000)), method: 8, declaredSize: 20_000 }]);
    expect(() => inspectZipCentralDirectory(archive)).toThrow(/коэффициент сжатия/i);
  });

  it('rejects CRC mismatch after extraction', async () => {
    const archive = await makeZip([{ name: 'note.txt', data: new TextEncoder().encode('hello'), declaredCrc: 1 }]);
    const [entry] = inspectZipCentralDirectory(archive);
    await expect(extractZipEntryBounded(archive, entry!, 1024)).rejects.toThrow(/контрольная сумма/i);
  });

  it('rejects truncated archives', async () => {
    expect(() => inspectZipCentralDirectory(new ArrayBuffer(12))).toThrow();
    const archive = await makeZip([{ name: 'note.txt' }]);
    expect(() => inspectZipCentralDirectory(archive.slice(0, -10))).toThrow();
  });

  it('honors an AbortSignal during extraction', async () => {
    const archive = await makeZip([{ name: 'note.txt', data: new TextEncoder().encode('hello'), method: 8 }]);
    const [entry] = inspectZipCentralDirectory(archive);
    const controller = new AbortController();
    controller.abort();
    await expect(extractZipEntryBounded(archive, entry!, 1024, controller.signal)).rejects.toMatchObject({ name: 'AbortError' });
  });
});
````

## `tsconfig.json`

````
{
  "compilerOptions": {
    "target": "ES2022",
    "useDefineForClassFields": true,
    "lib": ["ES2022", "DOM", "DOM.Iterable"],
    "module": "ESNext",
    "skipLibCheck": true,
    "moduleResolution": "Bundler",
    "allowImportingTsExtensions": true,
    "verbatimModuleSyntax": true,
    "moduleDetection": "force",
    "noEmit": true,
    "strict": true,
    "noUnusedLocals": true,
    "noUnusedParameters": true,
    "noFallthroughCasesInSwitch": true,
    "noUncheckedIndexedAccess": true,
    "noImplicitOverride": true,
    "noPropertyAccessFromIndexSignature": true,
    "types": ["vite/client", "vitest/globals", "node"]
  },
  "include": ["src", "tests", "e2e", "vite.config.ts", "playwright.config.ts"],
  "exclude": ["dist", "node_modules", "test-results", "playwright-report"]
}
````

## `vite.config.ts`

````
import { defineConfig } from 'vitest/config';

export default defineConfig({
  base: './',
  plugins: [{
    // Vite's HMR socket is allowed only while serving locally. Production HTML
    // keeps connect-src restricted to the application's own origin.
    name: 'fileforge-development-csp',
    apply: 'serve',
    transformIndexHtml(html: string) {
      return html.replace("connect-src 'self'", "connect-src 'self' ws://127.0.0.1:*");
    },
  }],
  server: {
    host: '127.0.0.1',
    port: 5173,
    strictPort: true,
  },
  build: {
    target: 'es2022',
    sourcemap: false,
    cssCodeSplit: true,
    reportCompressedSize: true,
    chunkSizeWarningLimit: 350,
    rollupOptions: {
      output: {
        manualChunks: {
          'file-libraries': ['jszip', 'dompurify'],
        },
      },
    },
  },
  worker: {
    format: 'es',
  },
  optimizeDeps: {
    include: ['jszip', 'dompurify'],
  },
  test: {
    environment: 'node',
    include: ['tests/**/*.test.ts'],
    clearMocks: true,
    restoreMocks: true,
    testTimeout: 20_000,
    hookTimeout: 20_000,
  },
});
````

