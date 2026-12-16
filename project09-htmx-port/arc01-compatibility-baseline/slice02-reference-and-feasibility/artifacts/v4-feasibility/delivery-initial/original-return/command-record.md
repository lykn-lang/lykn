# Delivery batch command record

This record covers the final generated candidate under
`/private/tmp/lykn-p09-v4-s02-delivery.20261216/source-workspace`. All final
Lykn commands ran from that directory with
`DENO_DIR=/private/tmp/lykn-p09-v4-s02-delivery.20261216/deno-cache` and the
pinned Lykn CLI
`/private/tmp/lykn-p09-v4-s02-cc.20261216/target/lykn/compiler-c12e0da/debug/lykn`
(SHA-256 `0691ccafa38fbfdd188d7b1f70c8a7f76f9d0ec5ff3a379d06d2542b317d3dbc`,
version `lykn 0.6.0`). No warnings were emitted.

## Final Lykn checks and generation

| Command | Exit | Stdout | Stderr |
|---|---:|---|---|
| `lykn fmt --check fixture/delivery-server.lykn fixture/delivery-observer.lykn fixture/delivery-classic-entry.lykn fixture/delivery-negative-entry.lykn fixture/delivery-esm-entry.lykn fixture/delivery-esm-bridge-a.lykn fixture/delivery-esm-bridge-b.lykn` | 0 | `commands/lykn-fmt.stdout` (empty) | `commands/lykn-fmt.stderr` (empty) |
| `lykn check fixture/delivery-server.lykn fixture/delivery-observer.lykn fixture/delivery-classic-entry.lykn fixture/delivery-negative-entry.lykn fixture/delivery-esm-entry.lykn fixture/delivery-esm-bridge-a.lykn fixture/delivery-esm-bridge-b.lykn` | 0 | `commands/lykn-check.stdout` (empty) | `commands/lykn-check.stderr` (seven files report `ok`; full output retained) |
| `lykn lint fixture/delivery-server.lykn fixture/delivery-observer.lykn fixture/delivery-classic-entry.lykn fixture/delivery-negative-entry.lykn fixture/delivery-esm-entry.lykn fixture/delivery-esm-bridge-a.lykn fixture/delivery-esm-bridge-b.lykn` | 0 | `commands/lykn-lint.stdout` (empty) | `commands/lykn-lint.stderr` (`no lint findings (7 file(s))`) |
| `lykn build` | 0 | `commands/lykn-build.stdout` (empty) | `commands/lykn-build.stderr` (both workspace members built) |
| `lykn dist` | 0 | `commands/lykn-dist.stdout` (empty) | `commands/lykn-dist.stderr` (both workspace members staged) |

Before the final build, owned generated `target/lykn/` output was removed. The
final build and dist both ran cleanly against the restored, byte-identical
candidate `fixture/deno.json`; generated targets were not edited by hand. The
actual final arguments, output streams and every file under this root are
covered by the accompanying SHA-256 manifest.

## Final generated Deno checks

Pinned Deno is
`/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno` (SHA-256
`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`, version
`deno 2.9.6`, V8 `15.0.245.2-rusty`, TypeScript `6.0.3`). Each command ran from
the source-workspace root with the same explicit DENO_DIR and
`--config ./fixture/deno.json --lock=./fixture/deno.lock`.

| Command suffix | Exit | Result |
|---|---:|---|
| `target/lykn/build/htmx-fixture/delivery-server.js` | 0 | stdout/stderr empty |
| `target/lykn/build/htmx-fixture/delivery-observer.js` | 0 | stdout/stderr empty |
| `target/lykn/build/htmx-fixture/delivery-classic-entry.js` | 0 | stdout/stderr empty |
| `target/lykn/build/htmx-fixture/delivery-negative-entry.js` | 0 | stdout/stderr empty |
| `target/lykn/build/htmx-fixture/delivery-esm-entry.js` | 1 | Deno resolves the browser-root import as `file:///upstream/htmx.esm.js` and reports TS2307; exact stderr retained |
| `target/lykn/build/htmx-fixture/delivery-esm-bridge-a.js` | 1 | Same browser-origin import limitation; exact stderr retained |
| `target/lykn/build/htmx-fixture/delivery-esm-bridge-b.js` | 1 | Same browser-origin import limitation; exact stderr retained |

Each invocation was exactly
`deno check --config ./fixture/deno.json --lock=./fixture/deno.lock <suffix>`;
its paired stdout/stderr files are `commands/deno-<filename>.stdout` and
`commands/deno-<filename>.stderr`. Deno's filesystem resolution is not evidence
about browser URL resolution. No mirror or generated import rewrite was made.

## Tooling, source and upstream pins

- Clean assigned source home: `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`,
  branch `release/0.6.x`, HEAD
  `c12e0da7373079be16b7f06a6cf45687a486242c`; status was clean.
- Upstream home:
  `/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream`, detached HEAD
  `b3ad39a947fe6ee48dd5e9958959e24964dac430`; status was clean.
- Classic asset SHA-256:
  `dist/htmx.js` =
  `2d0a5a6e4189173788d841e4ddd69426f129bf6f8434ca9c854f7b9e33c785d3`.
- ESM asset SHA-256:
  `dist/htmx.esm.js` =
  `de983374dc39cdaa5e4d09638b3cb9953ee8e82406a824565b738aa4c3b32a83`.
- SSE asset SHA-256:
  `dist/ext/hx-sse.js` =
  `e5146b0ce7793f9ae53b36d1fae2ae9257f1b46c43a5cdaaa60cb55292c9ce39`.
- Inherited lock SHA-256:
  `fixture/deno.lock` =
  `ff846e102d1e9367b3f92274981d5535aa770aaca11a9b2bd48fb181db5f8eb8`;
  it is byte-identical to the current candidate input and remained unchanged
  during final checks.
- `fixture/deno.json` SHA-256 is
  `fea8da5d85106c8100c3f398be59b706a8be79a74bb11d965dde5069ab836b06`,
  byte-identical to the source candidate. Every other copied source/config file
  was individually hash-compared with the candidate and matched.

## Development failures retained

Earlier pre-final attempts are not acceptance evidence and were not silently
removed. Initial formatter/compiler iterations reported an unterminated Lykn
list and an invalid bind-group scope; both were corrected before the final
source checks. A later addition of the bounded abort-settlement path also
required correcting one unterminated list. The last pre-final build caught a
`set!` used on a cell in `delivery-observer.lykn`; it was changed to `reset!`.
The final clean build and dist above ran after those corrections. No server,
HTTP request, browser, or IAB action was performed by this contributor; there
are no runtime receipts or observed browser outcomes in this batch.
