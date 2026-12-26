# Upstream frontend — recovery record

Review date: 2026-12-23.

## Verified public source

Repository: https://github.com/ismagilov99/fileforge

The public repository page is accessible and lists the `main` branch, `src/`, `tests/`, `e2e/`, `scripts/`, `index.html`, `package.json`, `package-lock.json`, `vite.config.ts`, `tsconfig.json`, Playwright config, CI and project documents. The repository README identifies FileForge 5.5.2. The raw `package.json` states engines `node >=24` and `npm >=11` and declares `npm@11.19.1` as package manager.

Relevant source references:
- Repository tree and root files: https://github.com/ismagilov99/fileforge
- Root package manifest: https://raw.githubusercontent.com/ismagilov99/fileforge/main/package.json
- Public live browser app, as declared by repository README: https://ismagilov99.github.io/fileforge/

## Not recovered into this handoff

The working container could not resolve external GitHub hosts (`Temporary failure in name resolution`). A local `git clone`/archive download did not succeed. Thus the public page confirms availability of upstream source, but this package does not include that complete upstream tree. No local upstream files have been fabricated or reconstructed from screenshots.

## Required recovery procedure

1. Obtain a full git clone or source archive of the upstream repository.
2. Record `git remote -v`, branch, exact commit SHA and clean/dirty status.
3. Preserve original root `package.json`, `package-lock.json`, Vite config, tsconfig, CSP, `src/`, tests, e2e, scripts, workflows and public assets.
4. Compare the recovered tree with the upstream public branch before any merge.
5. Inspect current `LIMITS` and browser memory constraints. Do not remove browser safety limits blindly; native Desktop streaming is a separate pipeline.
6. Review `apply-desktop-backend-candidate.ps1` and merge addon scripts/dependencies deliberately; do not overwrite existing project config.
7. Run the existing browser verification gates before and after the Desktop integration.
8. Wire the native adapter into existing UI only after grant, selection-session and Output Broker contracts are stable.

**Status: UPSTREAM EXISTS PUBLICLY / LOCAL RECOVERY NOT COMPLETED / UI INTEGRATION BLOCKED.**
