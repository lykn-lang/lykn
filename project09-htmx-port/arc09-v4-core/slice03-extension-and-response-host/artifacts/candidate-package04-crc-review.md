# S03 candidate package04 independent CRC review

Date: 2026-12-18. This is a static/provenance review of CC's immutable candidate package packet; CRC did not change package inputs, run a second consumer, or launch a candidate browser.

## Packet and reproduced identities

- Packet manifest: `/private/tmp/lykn-p09-s03-cc/candidate-package04/manifest.md`, SHA-256 `69f160d536553aba72b85a33b1038b1b71a2224cacc587712860634cf5f9ff8c`.
- Staged root package descriptor `/private/tmp/lykn-p09-s03-cc/candidate-package04/source-root/target/lykn/dist/htmx/deno.json`, SHA-256 `a0413699d832483f816a3281d929978e9a76807b35fe4280643b5fd4a4d98e63`, declares name `@lykn/htmx` and exports `./mod.js`. Staged `package.json` SHA-256 `ff773ba0f5addc2d1e625542f53f83a6e308e502db111b1957d69eb61057ba0e` declares matching name and root export.
- Staged module entry `/private/tmp/lykn-p09-s03-cc/candidate-package04/source-root/target/lykn/dist/htmx/mod.js`, SHA-256 `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`, imports/exports the actual staged `runtime.js`; runtime SHA-256 `fc8d13c312f10b291d9fbe8f11db534a18040c6082c3ee2a6a04fdffd9a97764`; staged `v4-runtime.js` matches freeze02 hash `4777917fadba289862dfe693e1b70c9467cd2830acde552508a9211167fbb7ad`.
- Copied source lock and source-root lock match accepted source SHA `89a16852b41ef458c283c0ec88d49f82b9a158f61f9c88df9d83692754afc8dc`; source mirror's `lib/` and `packages/` were checked recursively identical to assigned source. Manifest records first `lykn build` and `lykn dist` exits 0, outputs under scratch `source-root/target`, and no source tree writes.

## Cold root consumer scope

The Lykn source imports bare `@lykn/htmx`; compiled JS imports default and named exports and checks identity, version, selected API methods, and absence of `document`/`globalThis.htmx`. Actual cold run exited 0 with those values. However the consumer's own Deno import map maps `@lykn/htmx` directly to the staged `.../htmx/mod.js` file URL. This verifies cold import/evaluation of the staged root module and its relative module graph, but bypasses resolving the staged package directory through its `deno.json`/`package.json` name and export metadata. Do not call this full package-name/descriptor resolution evidence.

The exact command uses `--lock=cold-consumer.lock`; Deno did not materialize that local-only lock. There is no `cold-consumer.lock` in the packet, and the existing `deno.lock` is the copied source workspace lock (SHA above). Preserve the distinction: this successful local graph did not record a fresh lock; it did not use `--no-lock`. The separate attempt using the copied full workspace lock is preserved and failed before module evaluation while resolving workspace esbuild/acorn inputs over denied DNS. The later `--no-lock` diagnostic is not acceptance evidence.

## IIFE recipe and bundler provenance

The actual staged browser entry `/private/tmp/lykn-p09-s03-cc/candidate-package04/source-root/target/lykn/dist/htmx/browser.js` (SHA-256 `ccf1fb788a58ef218eff56f3c04b8821a9b69a6b9337f94b3a0a17032492673c`) was passed to the recorded pinned `deno bundle --format iife --platform browser` command with staged config and separate task-owned `iife.lock`. The normal attempt failed before bundle output on DNS. The identical retry fetched Deno's native esbuild helper package version 0.25.5 and succeeded; that exact recipe and cache are preserved in the manifest.

Keep the two esbuild inputs distinct: workspace `deno.lock`/generated `iife.lock` contain npm `esbuild@0.27.4` metadata, whereas the successful `deno bundle` command's own helper download is `@esbuild/darwin-arm64-0.25.5` (as shown in its exact stderr). The inspected cached native file under `deno-dir/dl/esbuild-0.25.5-1` belongs to the latter and should not be presented as the 0.27.4 package binary. The static generated script begins with an IIFE wrapper, has no top-level import/export, and includes reachable `globalThis.htmx = htmx`. This supports the requested literal script shape, not runtime startup.

## Disposition and limits

I found no mismatch in staged file identities, source mirror provenance, build/dist success, actual module evaluation, or the emitted IIFE shape. The cold consumer is useful staged-module evidence, with its package-resolution limit stated above. Candidate browser readiness still requires an actual native page/module run from the IIFE and exact HTTP-served asset/zero-state guards; this review grants no browser clearance. Full package descriptor resolution, additional RF rows, source clean-close, release, and publication remain unproved/open.
