# Candidate03 source/build record

## Inputs and ownership

Candidate root: `/private/tmp/lykn-p09-v4-s02-cc.iteration03.20261216`.
Source workspace is a fresh copy of source/config only from
`/private/tmp/lykn-p09-v4-s02-cc.iteration02.20261216/source-workspace-candidate02`;
the old 35-path manifest was independently checked before copying and all paths
returned `OK`. No generated targets were copied. The release source remains
read-only at clean `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`, branch
`release/0.6.x`, commit `c12e0da7373079be16b7f06a6cf45687a486242c`.

Compiler: `/private/tmp/lykn-p09-v4-s02-cc.20261216/target/lykn/compiler-c12e0da/debug/lykn`,
SHA-256 `0691ccafa38fbfdd188d7b1f70c8a7f76f9d0ec5ff3a379d06d2542b317d3dbc`,
`lykn 0.6.0`. Deno:
`/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, SHA-256
`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`,
`2.9.6`. Deno check used owned cache
`/private/tmp/lykn-p09-v4-s02-cc.iteration03.20261216/target/deno-check-cache`.

## Final source changes

`fixture/native-interop.lykn` labels the page `iteration03`, wraps the complete
`for-await-of` body in one `(do ...)`, puts the `swap! index` advancement after
both classification paths inside that block, and moves the pending-fetch
`try/catch/finally` into typed async `await-pending-fetch`. `run-abort` aborts
after held-entry confirmation, awaits that child, then records `after-await`;
the existing unconditional outer `finally`, bounded cleanup, and actual server
gate remain. `fixture/server.lykn` labels the visible page `iteration03`.
No compiler or generated-output changes were made.

## Commands and results

All source commands ran from
`/private/tmp/lykn-p09-v4-s02-cc.iteration03.20261216/source-workspace`.

- Pinned `lykn fmt --write fixture/native-interop.lykn fixture/server.lykn` —
  exit 0; both files reported `formatted`.
- Pinned `lykn check fixture/native-interop.lykn` — exit 0;
  `39 top-level expressions`.
- Pinned `lykn check fixture/server.lykn` — exit 0;
  `15 top-level expressions`.
- Pinned `lykn lint fixture/native-interop.lykn fixture/server.lykn` — exit 0;
  no findings across two files.
- Pinned `lykn build` after removing only this candidate's unfrozen owned
  `target/lykn/build` and `target/lykn/dist` directories — exit 0; both
  `@fixture/htmx-feasibility` and `@fixture/htmx-fixture` built.
- Pinned `lykn dist` — exit 0; both workspace members staged.
- `DENO_DIR=/private/tmp/lykn-p09-v4-s02-cc.iteration03.20261216/target/deno-check-cache`
  `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno check --config ./project.json
  --no-npm --no-remote target/lykn/build/htmx-fixture/server.js
  target/lykn/build/htmx-fixture/native-interop.js` — exit 0, no diagnostics.
- A direct pinned CLI compile to
  `target/lykn/native-interop-tail.js` exited 0 with five unused-binding
  warnings (`trace-element`, `request-url`, `handlers-ready-element`,
  `mutate-references`, `diagnostics-element`). The actual full workspace build
  above is the served artifact; the direct output is retained only as a fresh
  emitted-source inspection. A separate minimal Lykn repro compile is recorded
  in `candidate03-do-body-review.md`.

## Emitted source inspection

The full built `native-interop.js` contains `awaitPendingFetch` as its own
async function, with pending await/catch/finally and one `trace.push("finally")`.
`runAbort` executes `await awaitPendingFetch(...)` before its
`trace.push("after-await")`; it retains a separate outer cleanup `finally`.
The complete built `consumeStream` has one `for await` body block. The byte
classification, guarded C3 acknowledgement, A9 branch, bounded mismatch
cancellation, and `index.value = ... + 1` all occur within that block, with the
write after classification and before its closing brace. The actual server
emits C3 and records it before waiting on the bounded ack gate, records the ack
before A9 write, and records bounded held/stream gate outcomes. Deno type-check
passed for the built server and module. These checks establish generated code
shape/type-check only; browser behavior remains unrun pending independent CRC
review and root's fresh IAB operation.
