# Arc09 Slice01 independent readiness findings at c91d03e

Date: 2026-12-17
Candidate: `c91d03ebbf423e8a8af0bf303865ccac0d5f2910` (`codex/project09-arc09-core`)
Owned reproduction snapshot: `/private/tmp/lykn-p09-arc09-s01-crc/repro/source58d` (detached exact c91d03e)
Source-only finding record; no browser operation or RF acceptance is claimed.

## Applicability and source comparison

The candidate is frozen at c91d03e, clean at inspection. `git diff --exit-code 58d1f2f29954cb663fef3d73c6e181da39d40e74 c91d03ebbf423e8a8af0bf303865ccac0d5f2910 -- lib/htmx test/htmx` returned 0: the seven-file product package and its cold-import test are unchanged from the initial source candidate. `git diff --exit-code e2502141b27f6949b093b703223cb25486d5791f c91d03ebbf423e8a8af0bf303865ccac0d5f2910 -- examples/htmx-v4/fixture/main.lykn examples/htmx-v4/fixture/protocol-check.lykn examples/htmx-v4/fixture/receipt-reader.lykn examples/htmx-v4/fixture/index.html examples/htmx-v4/README.md` returned 0. The only e250→c91 diff is 24 lines in `fixture/observer.lykn`, renaming the shadowing local at its `witness-passes` function (the observed `:171` binding is now `witness-source-id`). This is a semantic rename only; it does not alter either finding below or any server/predicate bytes.

The upstream comparison pin remains clean commit `b3ad39a947fe6ee48dd5e9958959e24964dac430` at `/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream`. No product runtime discrepancy has been inferred from fixture-oracle findings.

## Finding RF02: intermediate live identity snapshots do not gate ACK

In `examples/htmx-v4/fixture/observer.lykn`, `ref-snapshot` calculates `sameCtx` and `sameRequest` against the references saved at config at lines 288–293, and includes these booleans in each phase snapshot at lines 343–346. `witness-passes` reads `refs-same` only from its single terminal snapshot at lines 175 and checks it in the case predicates; `post-ack` invokes that predicate from the terminal request event at lines 388–409. It never checks the earlier snapshots for `before:request`, `before:response`, `after:request`, `before:swap`, `after:swap`, or `finally:swap` (nor their available `ctx`-bearing phases). Thus a runtime that substitutes a clone for an intermediate event and later restores the original before `finally:request` can still receive a green whole-case ACK. The captured trace is useful raw evidence but the ACK is not a gate for the required per-stage continuity.

This affects the RF02 oracle, not product code. The refinement should gate the aggregate over applicable captured ctx-bearing phase snapshots, requiring each to have strict same-context and same-request identity; settle events expose task details instead and require their existing task correlation rather than an invented ctx field.

Evidence strength: static inspection of exact source, SHA-256 `6a7d06009b09686e7de210ea704f59115d0ffa7f5a8840c2d4af75116b45ae7a` for c91 `observer.lykn`. No browser or protocol acceptance is claimed.

## Finding RF04: event ordering is counted but not asserted

The observer appends snapshots in actual arrival order (`append-trace`, lines 40–46) and `phase-count` can establish that required phases occurred, but `witness-passes` only compares counts at lines 176–189 and case-specific branches at lines 193–269. There is no sequence/index predicate. Consequently the green ACK checks phase presence/counts and terminal cleanup, but not ordering such as `response:error` before swap or `finally:swap` before `finally:request`. These orderings are part of the RF04 contract in the initial slice prompt/ledger. Root can manually inspect raw IAB traces, but the helper's green ACK must not be described as proving event ordering; either gate the required ordered subsequences or retain the raw trace as an explicit manual RF04 observation.

Evidence strength: static inspection of same c91 `observer.lykn` SHA above. This is an oracle-strength limitation, not a product behavior conclusion or IAB result.

## Independent unchanged-product checks at c91

Exact CLI `/private/tmp/lykn-p09-arc09-s01-crc/repro/tools/lykn`, SHA-256 `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`, version `lykn 0.6.0`; exact Deno `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, version 2.9.6, SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`. Commands ran only in the owned clone, with `DENO_DIR=/private/tmp/lykn-p09-arc09-s01-crc/repro/deno-cache`.

- `lykn build` at source root: exit 0; five packages built.
- `lykn dist` at source root: exit 0; five packages staged.
- `lykn build` at `examples/htmx-v4`: exit 0; standalone example built.
- `lykn test --out-dir /private/tmp/lykn-p09-arc09-s01-crc/repro/cold-test test/htmx/cold-import_test.lykn`: exit 0; 1 passed, 0 failed. Locked existing JSR/npm resolution was permitted by the task and completed into the owned cache after restricted-sandbox DNS failures; no npm install or bypass flag was used.
- Deno 2.9.6 `deno bundle --format iife --platform browser --output /private/tmp/lykn-p09-arc09-s01-crc/repro/classic.js target/lykn/dist/htmx/browser.js`: exit 0, bundled 3 modules, experimental-bundler warning. Output SHA-256 `880279d44d3ea95c713ffbf49e634695f67f6565ef8d088b2541e3409f5857a0`.

The generated `target/lykn/dist/htmx` contains `mod.js`, `runtime.js`, `v4-runtime.js`, `browser.js`, and corresponding declarations. Source and generated export paths match; the module graph has no SSE/live import. These are independent build/stage/cold-test/bundle checks, not HTTP protocol proof, browser parity, full `make check`, or acceptance of any RF. The eight real protocol controls have not yet been run in this record.

## c91 fresh emitted-output review and actual HTTP protocol reproduction

The standalone example was rebuilt at c91 using the command already recorded above. Generated output identities:

- `examples/htmx-v4/target/lykn/build/htmx-v4-example/observer.js`: SHA-256 `3f3aaa5c3e724045f311baacc514ac1405a3d01eb5b2cb41b34a89cf5c6b8e24`.
- `.../main.js`: SHA-256 `0e77719c2f0aec4ec0fa6ee519d57b23842f14c395a69e83ee11025963a79251`.
- `.../protocol-check.js`: SHA-256 `d2d9da7364d0632d2250d8f9f555c45e32cb032577797f3e94c4ea998fc4da20`.
- `.../receipt-reader.js`: source Lykn compiles to a typed-resolved string reader, checks `request.body === null` before acquiring a reader, bounds bytes to 65536 and read time to five seconds, bounds cancel settlement to one second, and releases the reader lock in `finally`; generated reader contains `bodyStream`, `reader.cancel`, and `reader.releaseLock` (lines 19–85).

The emitted observer confirms the two source-only limitations above: `witnessPasses` begins at line 234, renames the variable to `witnessSourceId` at 235, and computes only terminal `refsSame` at 239. `refSnapshot` calculates strict `sameCtx` and `sameRequest` at lines 283–284, but the predicate never reduces earlier phase snapshots. `appendTrace` keeps actual arrival order (lines 35–38) but no ordered sequence check exists in the gate. The emitted main/server and protocol check correspond to the reviewed Lykn sources: `handleAck` begins at main.js:233, `handleRequest` at 388, positive GET control at protocol-check.js:171, and unknown-path cancellation discriminator at :178. This emitted inspection rules out a compiler-emission discrepancy for these two oracle limitations; it does not prove browser execution.

### Real loopback protocol controls

I ran the actual generated server and Lykn protocol client with the exact frozen source at c91. The source server binds only `127.0.0.1:8139`. The exact compiler was `/private/tmp/lykn-p09-arc09-s01-crc/repro/tools/lykn` (`lykn 0.6.0`, SHA `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`); Deno was `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno` 2.9.6 (SHA `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`). Both used `DENO_DIR=/private/tmp/lykn-p09-arc09-s01-crc/repro/deno-cache`; no npm install or source/helper JS was used. The first default-sandbox server invocation was denied at `Deno.serve` with `PermissionDenied` despite the scoped allow-net. The authorized repeat used `require_escalated` only for the real loopback server/client; no broader Deno permissions were added.

Server invocation cwd: `/private/tmp/lykn-p09-arc09-s01-crc/repro/source58d/examples/htmx-v4`.

```text
DENO_DIR=/private/tmp/lykn-p09-arc09-s01-crc/repro/deno-cache PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:$PATH /private/tmp/lykn-p09-arc09-s01-crc/repro/tools/lykn run --no-prompt --allow-net=127.0.0.1:8139 --allow-read=/private/tmp/lykn-p09-arc09-s01-crc/repro/source58d/examples/htmx-v4 --allow-read=/private/tmp/lykn-p09-arc09-s01-crc/repro/source58d/target/lykn/dist/htmx --allow-read=/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream/dist --allow-read=/private/tmp/lykn-p09-arc09-s01-crc/repro/classic.js fixture/main.lykn 8139 /private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream/dist /private/tmp/lykn-p09-arc09-s01-crc/repro/source58d/target/lykn/dist/htmx /private/tmp/lykn-p09-arc09-s01-crc/repro/classic.js
```

The real server wrote `Listening on http://127.0.0.1:8139/` to stderr, stdout empty. It was stopped with Ctrl-C after protocol completion (session exit 130, expected signal termination). Protocol client cwd was the same; command and exit:

```text
DENO_DIR=/private/tmp/lykn-p09-arc09-s01-crc/repro/deno-cache PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:$PATH /private/tmp/lykn-p09-arc09-s01-crc/repro/tools/lykn run --no-prompt --allow-net=127.0.0.1:8139 --allow-read=/private/tmp/lykn-p09-arc09-s01-crc/repro/source58d/examples/htmx-v4 fixture/protocol-check.lykn
exit 0
```

The actual protocol client issued all 8 genuine HTTP actions to the same server/predicate and reported `PROTOCOL CHECK PASS: 8 literal controls`; stderr was empty. The preserved full raw output is `/private/tmp/lykn-p09-arc09-s01-crc/repro/protocol-client.stdout`, SHA-256 `8f8041f42a61dad60a3b59acb031d6774e4d19e3bdda16980abd247161307fee`; client stderr is empty (`e3b0...b855`). Server startup stderr is `/private/tmp/lykn-p09-arc09-s01-crc/repro/protocol-server.stderr`, SHA-256 `8197776b4f21999f542aa4c3e778edbd8e5061fde5b1be974d7eed1b74123d49`; server stdout is empty.

| Control | Run ID | Receipt | Global delta | Mismatches |
| --- | --- | ---: | ---: | --- |
| positive literal GET | `4f11bc78-3c9f-4c5b-942b-df288683513d` | 200 | 1 | none |
| positive literal POST | `3bac14ef-050e-491c-a7e3-b6460841062f` | 200 | 1 | none |
| positive cancellation, zero entries | `955c5804-5bbf-43d4-9fe8-e9f43764bbe1` | 200 | 0 | none |
| wrong GET method | `094ad9a2-f74b-4521-9336-48592d19ac91` | 409 | 1 | `method` |
| extra legacy query tag | `3bd31ca6-3a8f-44bf-a51a-6fc26068ed90` | 409 | 1 | `query`, `query.tag` |
| wrong POST field | `62134bc0-d7b5-44d7-b08e-8283b10a7ba7` | 409 | 1 | `body` |
| wrong `X-Probe` | `e8d3bf1d-5bb4-4433-ae65-ef8cf0eeb8cc` | 409 | 1 | `header.X-Probe` |
| cancellation followed by unknown path, missing run ID | `abfb1fd1-6a12-4f7b-9d21-dbdeec9004cb` | 409 | 1 | `global-entry-count` |

These are direct real HTTP observations of the server-owned receipt predicate, not htmx/product behavior, fake browser events, or a browser pass. The positive GET record contains `tag=a,b,c`, no body/content-type, `HX-Source=form#get-form`, current URL, target/type, Accept, and changed probe. Positive POST records actual encoded request body in completion and changed probe/header. The negative unknown-path control records `runId=null`, actual `HX-Request:true`, and global sequence, proving path/key changes do not evade the application-entry delta. One clean no-request case was exercised; RF04 actual config/before-request product cancellation remains a browser runtime obligation.

This reproduction supports the literal HTTP ACK predicate and rejects the five nominated bad HTTP inputs at c91. It cannot support browser-local phase identity/order, actual product request behavior, ESM/classic browser behavior, or any RF acceptance. The two observer gating limitations remain material and must be corrected/covered before native readiness; root remains exclusive IAB operator.

## Follow-up: accepted staged classic recipe and cold staged consumer

CDC noted that the first bundle attempt above used Deno's auto-detected root config and no explicit owned lock. I preserved that earlier output, then completed the exact recipe against the staged package config and a copied, owned lock. The lock was copied from the exact source snapshot's `deno.lock` (initial owned copy hash `89a16852b41ef458c283c0ec88d49f82b9a158f61f9c88df9d83692754afc8dc`) to `/private/tmp/lykn-p09-arc09-s01-crc/repro/bundle.lock`. With cwd `/private/tmp/lykn-p09-arc09-s01-crc/repro/source58d`, pinned Deno2.9.6, and the same owned DENO_DIR, I ran:

```text
deno bundle --config target/lykn/dist/htmx/deno.json --lock /private/tmp/lykn-p09-arc09-s01-crc/repro/bundle.lock --format iife --platform browser --output /private/tmp/lykn-p09-arc09-s01-crc/repro/classic-with-owned-lock.js target/lykn/dist/htmx/browser.js
```

Exit 0; experimental bundler warning; bundled 3 modules. Deno updated only the owned lock to SHA-256 `e1e8e69254967b1cbe46883b10aa26e242c987e2f1c128f427ea3592c45e3ed0`; it did not alter the source snapshot lock. The output is byte-identical to the initial IIFE (`cmp` exit 0), SHA-256 `880279d44d3ea95c713ffbf49e634695f67f6565ef8d088b2541e3409f5857a0`. Inspection shows the bundled browser global assignment `globalThis.htmx = htmx` at line 425 and no top-level import/export declarations. Staged source module imports remain only the local `mod.js -> runtime.js -> v4-runtime.js` graph and `browser.js -> runtime.js`; there are no package imports to SSE/live modules.

I also authored a one-off surface-Lykn staged consumer at `/private/tmp/lykn-p09-arc09-s01-crc/repro/staged-consumer.lykn` and ran it with the same CLI, no network permission, and read access only to owned scratch and staged `@lykn/htmx`. It imported the actual staged `mod.js` with no browser globals and asserted default/named export object identity, version `4.0.2`, config object identity/default settle delay 1, and process identity. Exit 0, stdout `staged cold ESM consumer PASS`, stderr empty. This is an actual cold staged import check, separate from the existing source-mapped cold-import unit test; it does not establish browser execution or complete package behavior.
