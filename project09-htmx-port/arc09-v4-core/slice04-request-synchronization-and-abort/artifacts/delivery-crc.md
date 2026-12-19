# S04 frozen package/cold-consumer CRC spot review

## Inputs and identity

- Staged product root: `/private/tmp/lykn-p09-s04-stage.CBf9HG`; actual source commit `8edc648ff7e5cd96415bf9278939ee06696bd52c`; product runtime source SHA256 `2a3398ed6bd2c75c9007a2ad5f73e3dd70446d54f6225124c3dd4b4977485bdb`.
- `candidate.sha256` SHA256 `3964c4d4fdcf72cea3262d34ba45f83fec7275db126272e26333d7ccfd319276`; its 16 entries match candidate dist tree. Queue module SHA `c20d91f045638615ab6077f47552f78796ceb3efe16fcfebe055f8a53f3fcd60`; runtime module SHA `f732aef5cb21350bb251fa176f12a2ba5c69fc896326d240f0e88b14401c48b2`.
- Compiler `bin/lykn` SHA `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`; Deno `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno` SHA `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71` (2.9.6); prescribed esbuild binary SHA `58d144357454bca840167171380785b133b1e5e682d0c51afa8c80158bfd3f8a`.
- Candidate package `package.json` SHA `ff773ba0f5addc2d1e625542f53f83a6e308e502db111b1957d69eb61057ba0e`, actual package-name root export only (`"." : "./mod.js"`). Consumer config SHA `bacecb72ee23f0747932d74c38f7bb94b833a8fefd0979f6795158276d1dd0e1`; workspace is `./target/packages/htmx`. `diff -qr candidate consumer-good/target/packages/htmx` returned no differences, so the named workspace import resolves the byte-identical staged package, not an alias/direct file import.

## Code, emission, consumer evidence

Read candidate ESM root/runtime/v4-runtime/HCON/request-queue graph and consumer source/config. Consumer imports `@lykn/htmx` by workspace name, checks default==named, version4.0.2, actual process/swap functions, pre-import and post-import `typeof document/window === "undefined"`, no global `htmx`, and no root `makeRequestQueue`. A separate compiled consumer imports `@lykn/htmx/v4-request-queue.js` to check exports rejection.

Actual parent-retained Deno result: stdout `{"version":"4.0.2","sameDefaultNamed":true,"prestate":{"globalHtmxPresent":false,"documentType":"undefined","windowType":"undefined"},"documentType":"undefined","windowType":"undefined","globalHtmxPresent":false,"privateQueueOnRoot":false}`, stderr empty. Actual negative stdout empty; stderr says `Unknown export './v4-request-queue.js' for '@lykn/htmx'` and only `.` is exported.

Independent reproduction used an isolated empty CRC cache to `/private/tmp/v4-a09-s04-crc-consumer-deno-dir`, not the parent cache. Exact argv was:

```sh
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --cached-only --frozen --lock ./consumer.lock --config ./deno.json ./target/lykn/consumer.js
```

and same argv ending `./target/lykn/private-subpath.js`. Cwd for both: `/private/tmp/lykn-p09-s04-stage.CBf9HG/consumer-good`; environment: `DENO_DIR=/private/tmp/v4-a09-s04-crc-consumer-deno-dir`. Positive exit0, negative exit1. Raw positive stdout SHA `ae0abb76c5e5b68bc63cd52f107279efcd834a8e9d63b8acf0192c3e070b3a59`, stderr empty SHA `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`; negative stdout empty same SHA, stderr SHA `447372347a2fc536ccfbd6233e06b9ec709318c28cc66b28962348a62e17f978`. (These raw outputs are separate CRC-owned files under `/private/tmp/v4-a09-s04-crc-consumer-*`.)

The staged classic bundle `classic.js` SHA256 is `8c56ceedc10cbac1f78677ccd8767df81648e812f7f747560f3e6b19dff6a301`. Its actual opening is an IIFE wrapper; tail closes `})();`; `rg -n '^(import|export)\\b'` returns no top-level ESM declarations. Parent bundle log reports Deno 2.9 experimental bundle and `Bundled 5 modules`; stderr SHA `1e4195261e57644d5201db41f2ac6cc37851432d4b737d0b567019c4fdb0020e`. This static wrapper/graph check does NOT establish browser syntax acceptance or actual plain-script native startup; those goals remain pending. The bundle log alone does not preserve exact argv, which must remain a gate receipt obligation if not retained elsewhere.

## Limitation and disposition

`consumer.lock` is absent in `consumer-good`; `bundle.lock` is absent at stage root. Despite `--lock` and `--frozen` flags, no lock materialized for this local-only graph, so no lock digest or dependency integrity claim is made. No `--no-lock` was used. Parent stage records actual `lykn dist` exit0; retained `dist.stdout` empty, `dist.stderr` SHA `ab2d93f072ece019edeb2990562a0a4c27b30f0a4ffc6dd5dbd40f87e3247f57`. I did not rerun `build`, `dist`, tests, full suite, fixture protocol, or browser. This spot review supports the exact staged ESM workspace-name consumer/cold-import/private-export behavior at the shown identities. It does not prove browser startup, true classic runtime semantics, lock integrity, type declaration quality, HTTP request behavior, release readiness, or any S04 ledger row closure. All eight RF rows remain OPEN.

Independent manifest check: from cwd `/private/tmp/lykn-p09-s04-stage.CBf9HG`, `sha256sum -c candidate.sha256` exited0 and printed OK for all16 staged entries.

## Narrow inventory and browser-evidence addendum (2026-12-18)

Correction to the visible-file inventory above: `candidate.sha256` contains 16 entries and covers the 16 non-hidden visible package files. The physical candidate tree contains 17 files because it also has the 10-byte hidden `candidate/.build-stamp`. The separate full manifest `/private/tmp/lykn-p09-s04-stage.CBf9HG/candidate-tree.sha256` has 17 entries and SHA-256 `d60be15dca1de983aa1b7bd77bf34193df1bf205926af65f503fd002424143d4`; `sha256sum -c candidate-tree.sha256` from stage root exited 0 for all17. The marker SHA-256 is `36ae8d6de2dffc3218b38216dc2bbc66c7117215951ce2f97029e8020fe1d2aa`. Independent `diff -qr candidate consumer-good/target/packages/htmx` produced no differences, and both marker copies have that same hash. This establishes marker presence and byte identity in the copy; it makes no marker-integrity claim.

The browser syntax/plain-script startup goals, previously pending above, are separately established by the retained accepted native candidate-classic runs: S2 regression receipt `/private/tmp/v4-a09-s04-s2-classic-crc-guard.md` and finite SSE receipt `/private/tmp/v4-a09-s04-finite-classic-crc-guard.md`, with their operator records and trace summarized in `/private/tmp/v4-a09-s04-classic-offline-reconciliation.md`. No browser action or runtime rerun was made for this addendum. The absent `bundle.lock` and `consumer.lock` limitation remains; this does not establish lock digest or dependency-integrity evidence. All eight S04 RF rows remain OPEN.
