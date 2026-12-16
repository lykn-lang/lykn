# Exact assembly command record

Candidate root: `/private/tmp/lykn-p09-v4-s02-final-workspace.20261216`.
Source cwd: `source-workspace/`, except where noted. The final tool binary is
`/private/tmp/lykn-p09-v4-s02-cc.20261216/target/lykn/compiler-c12e0da/debug/lykn`
(0.6.0, SHA-256 in `external-identities.sha256`). Deno is
`/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno` (2.9.6). The exact external
lock is `records/deno.lock`, SHA-256
`ff846e102d1e9367b3f92274981d5535aa770aaca11a9b2bd48fb181db5f8eb8`.
Deno module operations used an explicit owned `DENO_DIR` and that lock; no
network, npm, broad permission or install flags were used.

## Full composed Lykn workspace

Commands from `source-workspace/` (the shell expanded `fixture/*.lykn` and
`lib/htmx/*.lykn` to the 25 files in `source-lykn-inventory.txt`):

- `lykn fmt --check fixture/*.lykn lib/htmx/*.lykn` — exit 0;
  `full-fmt.stdout`, `full-fmt.stderr`, `full-fmt.exit`.
- `lykn check fixture/*.lykn lib/htmx/*.lykn` — exit 0 across all 25;
  per-file output is in `full-check.stderr`, exit in `full-check.exit`.
- `lykn lint .` — exit 0, no findings across 25;
  `full-lint.stdout`, `full-lint.stderr`, `full-lint.exit`.
- `lykn build` — exit 0, both workspace packages;
  run with `DENO_DIR=/private/tmp/lykn-p09-v4-s02-final-workspace.20261216/deno-dir`;
  raw files `full-build.{stdout,stderr,exit}`.
- `lykn dist` — exit 0, both workspace packages, same explicit cache;
  raw files `full-dist.{stdout,stderr,exit}`.

The exact Lykn output denominator is 25 source inputs, 29 build files and 57
dist files. No `target` or cache was copied from an earlier candidate.

## Fresh good marker-package consumer

The exact source/config inputs were copied from
`/private/tmp/lykn-p09-v4-s02-cc.20261216/consumer-good/`; config remains
`./target/packages/htmx-feasibility`. The generated `htmx-feasibility` package
was copied unchanged from this candidate's dist.

From `consumer-good/`:

- `lykn compile none.lykn -o target/lykn/none.js` — exit 0.
- `lykn compile root.lykn -o target/lykn/root.js` — exit 0.
- `lykn compile root-sse.lykn -o target/lykn/root-sse.js` — exit 0.
- For each compiled file, pinned Deno ran `info --json`, `run`, and
  `bundle --platform browser --format iife --sourcemap external`, with
  `--config ./deno.json --lock=<candidate>/records/deno.lock --no-remote
  --no-npm`. Info/run raw triplets are
  `consumer-good-{none,root,root-sse}-{info,run}.{stdout,stderr,exit}`;
  final successful IIFE triplets are
  `consumer-good-{none,root,root-sse}-iife-seeded.{stdout,stderr,exit}`.
  Every invocation used
  `DENO_DIR=/private/tmp/lykn-p09-v4-s02-final-workspace.20261216/consumer-good-deno-dir`.

An initial set of IIFE attempts is retained separately at
`consumer-good-{none,root,root-sse}-iife.{stdout,stderr,exit}`. Those attempts
used an owned DENO_DIR before its exact esbuild executable had been copied, so
Deno attempted a registry lookup and failed in the restricted network. The
real esbuild executable was then copied (not installed) to the DENO_DIR's
`dl/esbuild-0.25.5-1/esbuild-darwin-arm64`, hash
`58d144357454bca840167171380785b133b1e5e682d0c51afa8c80158bfd3f8a`; all
three seeded direct bundles succeeded. Initial failure records are not used as
package failures.

## Broken sibling control

`source-broken/` contains only the original source/config; it built and staged
from its own cwd. `lykn build` and `lykn dist` both exited 0, triplets
`source-broken-{build,dist}.{stdout,stderr,exit}`. The exact original
`consumer-broken` sources/config were copied without edits, and the generated
`htmx-broken-sibling-control` package was staged unchanged. From that consumer
cwd, `lykn compile main.lykn -o target/lykn/main.js` exited 0. Pinned Deno with
explicit `DENO_DIR=/private/tmp/lykn-p09-v4-s02-final-workspace.20261216/deno-dir`,
config, external lock, `--no-remote` and `--no-npm` ran `info --json`, `run`,
and the browser IIFE bundle. Raw triplets are
`consumer-broken-{compile,info,run,iife}.{stdout,stderr,exit}`. Info exited 0
with a `missing.js` error node; runtime and IIFE exited 1 with the actual
missing-module diagnostic.

## Generated Deno module checks

Pinned Deno from `source-workspace/` checked 19 supported generated JS files
(the three marker JS modules plus fixture browser, classic, server, observer,
reader and streams-classic modules) with
`--config=fixture/deno.json --lock=<candidate>/records/deno.lock --no-remote
--no-npm`, explicit `DENO_DIR=.../deno-dir`: exit 0 in
`deno-check-supported.{stdout,stderr,exit}`.

The same check was run against all four generated browser-root ESM entrypoints:
`esm-entry.js`, `delivery-esm-entry.js`, `racehistory-esm-entry.js`,
`streams-esm-entry.js`. Exit 1 with actual TS2307 errors for
`file:///upstream/htmx.esm.js` and `file:///assets/htmx.esm.js` is retained in
`deno-check-browser-root-esm.{stdout,stderr,exit}`. These are browser route
URLs; no filesystem mirror or generated edit was made.

## Integrity and comparisons

- Original 99-row B/D frozen manifest check: exit 0, 99 `OK` lines in
  `verify-bd-freeze.{stdout,stderr,exit}`.
- Original 61-row C06 frozen manifest check: exit 0, 61 `OK` lines in
  `verify-c06-freeze.{stdout,stderr,exit}`.
- All shared B/D/C source paths compare byte-identically; the B/D fixture
  descriptor selection is recorded above. `source-merge-cmp.exit` is 0.
- The four HF-01 A request/activation Lykn sources and their four current
  emitted browser/server JS files compare byte-identically with the original
  candidate01 source/build files; `a-request-source-emission-cmp.exit` is 0.
  Classic/ESM receipts and source/output hashes are recorded in
  `a-request-activation-identities.sha256`.
- Full generated directory comparisons are captured as `build-fixture-vs-*.diff`
  and `dist-fixture-vs-*.diff`. Exit 1 is expected for distinct file-set
  additions and dist metadata: compared common build bytes are identical,
  while C adds four modules, B/D contributes its 18 fixture outputs, and dist
  build stamps differ. `build-marker-vs-bd` exits 0; marker dist differs only
  in `.build-stamp`.
- Fresh output hashes and full lists are `source-workspace-manifest.sha256`,
  `consumer-output-manifest.sha256`, and the three inventory files. CRC marker
  comparison differs only in `.build-stamp`; full consumer JS comparison
  differs only by CRC's additional negative/replay outputs.
