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
