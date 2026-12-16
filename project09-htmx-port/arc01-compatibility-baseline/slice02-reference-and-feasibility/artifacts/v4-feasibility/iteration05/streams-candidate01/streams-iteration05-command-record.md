# Streams iteration05 command and source record

Candidate source workspace: `/private/tmp/lykn-p09-v4-s02-streams.iteration05.20261216/source-workspace`.

The candidate copied source/config only from the untouched dated04 freeze. No `target/` output was copied. The shared `server.lykn`, native interop source, package configs, project config, and marker package sources were preserved. Only `fixture/server-streams.lykn`, `fixture/streams-observer.lykn`, and `fixture/streams-esm-entry.lykn` were changed for iteration05.

Pinned inputs rechecked before work:

- Source checkout: `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`, branch `release/0.6.x`, commit `c12e0da7373079be16b7f06a6cf45687a486242c`, clean.
- Upstream checkout: `/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream`, commit `b3ad39a947fe6ee48dd5e9958959e24964dac430`, clean.
- Compiler `/private/tmp/lykn-p09-v4-s02-cc.20261216/target/lykn/compiler-c12e0da/debug/lykn`, SHA-256 `0691ccafa38fbfdd188d7b1f70c8a7f76f9d0ec5ff3a379d06d2542b317d3dbc`, version `lykn 0.6.0`.
- Deno `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`, version `2.9.6`.
- Upstream `dist/htmx.js`: SHA-256 `2d0a5a6e4189173788d841e4ddd69426f129bf6f8434ca9c854f7b9e33c785d3`.
- Upstream `dist/htmx.esm.js`: SHA-256 `de983374dc39cdaa5e4d09638b3cb9953ee8e82406a824565b738aa4c3b32a83`.
- Upstream `dist/ext/hx-sse.js`: SHA-256 `e5146b0ce7793f9ae53b36d1fae2ae9257f1b46c43a5cdaaa60cb55292c9ce39`.

## Final source checks

All commands below ran from the candidate source workspace. The pinned CLI was invoked by its full path.

`/private/tmp/lykn-p09-v4-s02-cc.20261216/target/lykn/compiler-c12e0da/debug/lykn fmt -w fixture/streams-observer.lykn fixture/server-streams.lykn fixture/streams-esm-entry.lykn`

Exit 0. Output: `fixture/streams-observer.lykn: formatted`; `fixture/server-streams.lykn: formatted`; `fixture/streams-esm-entry.lykn: formatted`.

`lykn check` was run separately on each of the nine `.lykn` inputs. Each exited 0 with: `fixture/streams-observer.lykn: ok (42 top-level expressions)`; `fixture/server-streams.lykn: ok (27 top-level expressions)`; `fixture/streams-classic-entry.lykn: ok (3 top-level expressions)`; `fixture/streams-esm-entry.lykn: ok (5 top-level expressions)`; `fixture/native-interop.lykn: ok (39 top-level expressions)`; `fixture/server.lykn: ok (15 top-level expressions)`; `lib/htmx/helper.lykn: ok (2 top-level expressions)`; `lib/htmx/mod.lykn: ok (3 top-level expressions)`; `lib/htmx/sse.lykn: ok (3 top-level expressions)`.

`/private/tmp/lykn-p09-v4-s02-cc.20261216/target/lykn/compiler-c12e0da/debug/lykn lint fixture/`

Exit 0. Output: `✓ no lint findings (6 file(s))`.

## Clean full build and dist

The only removal was the new candidate's owned `target/lykn/build` and `target/lykn/dist` trees; neither existed in the copied intake. `DENO_DIR` was `/private/tmp/lykn-p09-v4-s02-streams.iteration05.20261216/deno-cache`.

`rm -rf target/lykn/build target/lykn/dist && DENO_DIR=/private/tmp/lykn-p09-v4-s02-streams.iteration05.20261216/deno-cache /private/tmp/lykn-p09-v4-s02-cc.20261216/target/lykn/compiler-c12e0da/debug/lykn build`

Exit 0. Output: `@fixture/htmx-feasibility built in target/lykn/build/htmx-feasibility/`; `@fixture/htmx-fixture built in target/lykn/build/htmx-fixture/`.

`DENO_DIR=/private/tmp/lykn-p09-v4-s02-streams.iteration05.20261216/deno-cache /private/tmp/lykn-p09-v4-s02-cc.20261216/target/lykn/compiler-c12e0da/debug/lykn dist`

Exit 0. Output: `@fixture/htmx-feasibility staged in target/lykn/dist/htmx-feasibility/`; `@fixture/htmx-fixture staged in target/lykn/dist/htmx-fixture/`.

## Generated checks

Each command used `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno check --config project.json <path>` from the candidate workspace with the owned `DENO_DIR` above.

For both `target/lykn/build/htmx-fixture` and `target/lykn/dist/htmx-fixture`, checks of `server-streams.js`, `streams-observer.js`, and `streams-classic-entry.js` exited 0 with no output. Checks of `streams-esm-entry.js` exited 1 with:

```text
Check target/lykn/build/htmx-fixture/streams-esm-entry.js
TS2307 [ERROR]: Cannot find module 'file:///assets/htmx.esm.js'.
    at file:///private/tmp/lykn-p09-v4-s02-streams.iteration05.20261216/source-workspace/target/lykn/build/htmx-fixture/streams-esm-entry.js:1:18

error: Type checking failed.
```

The dist check reports the same TS2307 for its corresponding `target/lykn/dist/htmx-fixture/streams-esm-entry.js`. `/assets/htmx.esm.js` is a real browser-origin route in `server-streams.lykn`; local Deno checking cannot resolve it as a local file. No mirror, import rewrite, or generated edit was made.

## Correction-run command failures retained

- The first formatter invocation exited 1 with `fixture/streams-observer.lykn: unterminated list at 218:1`. The source grouping was corrected before final formatting and generation.
- An exploratory no-argument `/private/tmp/lykn-p09-v4-s02-cc.20261216/target/lykn/compiler-c12e0da/debug/lykn check` exited 1 with `Usage: lykn check <file.lykn>`. Final check commands each named their source file and exited 0.

No Deno server was started, no port was bound, and no browser was operated. Static checks, generated output inspection, and pinned byte identities do not establish runtime stream receipts, actual request headers, browser cursor transitions, rendered café, or decoder read boundaries. A later browser run must treat the response write/cursor observations as runtime claims; split C3/A9 reader-boundary evidence is inconclusive unless actual reads expose both chunks. No waitUntil-specific ordering assertion is included.
