# S05 iteration10 author return

## Intake and ownership

- Read the complete iteration10 prompt at planning commit `2682885a`, the current slice plan/ledger, approved cap proposal, host control-flow findings, CRC return05 and addendum, and companion loop inventory.
- Read the complete owned host source and preserved normal-emission preimage. Relevant source ranges covered parser 805–925, G4/finalizer 911–1253, L1 1418–1503, request/finally/after-request and cleanup 489–581, and L3/L4 1570–1807. Corresponding emitted ranges and the full emitted loop inventory were inspected.
- Read source `AGENTS.md`, `skills/lykn/SKILL.md`, guides `04-values-references.md` and `07-async-concurrency.md`, and the native async/interop sections of `06-functions-closures.md`. Read pinned upstream `src/htmx.js:570–645`.
- Only source path changed: `examples/htmx-v4-host/fixture/trigger-host.lykn`. No browser, backend, product, package, protocol, or other source action.

## Source and emission

- Baseline source SHA-256: `a7c479e73fecfaa82f493ffd99240c554a9cb6a1439de81c869827cd3ffb8702`.
- Preserved pre-correction normal host emission: `target/lykn/build/htmx-v4-host/trigger-host.js`, SHA-256 `23fbb004a68585d792e26e9122facce6633575272b02734ffcfe1a6b8b1667ec`, copied byte-identically to `trigger-host-pre10.js` in this directory.
- Final source file SHA-256: `739d0df495cc3212f089665585204174953418b7c8a726d4720370aa484a128c`.
- Final source Git blob id: `92daa92a600e5a709b12289cd5e3e3ac3d5459a2`.
- Final normal emitted host SHA-256: `9ff7ce29c74078937a9edb56583c01fb88d567ac42d862380e25af6fea81b603`. It is byte-identical to the pinned direct compile output.
- Unchanged actual emitted inputs: server `9fa5538e5bf4be182568577b6a36fa0325bfebff2a02acb7cf5039cd27bda76a`, protocol `b9f1f12a916897811655b8d4c174a5733122eb1511e08cfd97d407eb6873f430`, reader `ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554`.

## Six-locus semantic map

1. The parser has explicit expected-null and structured-result arms per input. The primitive error arm checks exact type/string, increments and records inside that arm. The whole corpus loop closes before the 45/44/45 aggregate, completion record and real `onTrigger` installation.
2. G4 closes the native click loop before its aggregate. The G4 branch then closes before E1, E2, E3, E4, E5 and L3 sibling checks. All 14 supported case predicates lead to one supported-case/failure barrier, detached result record and PASS update.
3. L1 reads numeric `globalThis.__triggerL1GuestCount` as a property in both final assertion and record.
4. G1 reads both values through native `Map.get`. It requires `typeof requestFormPresent === "boolean"`, exact `false`, and exact submitter ID `g1-submit`.
5. L3 uses the unboxed cleanup record’s direct fields and retains its state/queue identity checks.
6. `after:request` remains the successful-response counter. A private `WeakMap` increments only in the actual `finally:request` observer, keyed by the actual ctx. A0 and A2 are saved only as distinct ctx identities. L4 observes the actual AbortError/signal, waits for that ctx’s finally count, verifies no response/raw and restored resources before retirement, and checks counts unchanged afterward. The L3 finalizer requires terminal A0/A2/B1 counts each 1, successful after counts A/B each 1, and A0 !== A2.

The prior emitted chain had 26 loop sites. Final host output has 22, including one new 6-second-bounded `l3WaitTerminal` observation loop. The other five unchanged chain loops keep total emitted inventory at 27.

## Final gates

Pinned CLI `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn`, SHA-256 `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`. Pinned Deno `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno`, SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`. Each command used `PATH=/private/tmp/lykn-p09-s01-tools.ehSZ5Z:/usr/bin:/bin:/usr/sbin:/sbin` and `DENO_DIR=/private/tmp/lykn-p09-s10-cc/deno-dir`. The browser bundler used that owned cache path; the recorded DNS failure is its actual exit, with no cache installation or fallback.

- Cwd source root `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`; argv `lykn check examples/htmx-v4-host/fixture/trigger-host.lykn`; exit 0, `ok (3 top-level expressions)`.
- Same cwd; argv `lykn lint examples/htmx-v4-host/fixture/trigger-host.lykn`; exit 0, no findings.
- Cwd `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host`; argv `lykn build`; exit 0, example built under its normal ignored target.
- Same example cwd; argv `deno lint target/lykn/build/htmx-v4-host/trigger-host.js`; exit 0, `Checked 1 file`.
- Same example cwd; argv `deno check target/lykn/build/htmx-v4-host/trigger-host.js`; exit 0, no diagnostics.
- Same example cwd; argv `deno bundle --no-check --platform browser --output /private/tmp/lykn-p09-s05-cc-iteration10/trigger-host-browser-bundle.js target/lykn/build/htmx-v4-host/trigger-host.js`; exit 1. Deno reported its experimental warning and could not resolve `@esbuild/darwin-arm64` because network DNS was unavailable. No install, fallback, or retry was used. Deno lint/check successfully parsed the affected emitted module.
- `git diff --check -- examples/htmx-v4-host/fixture/trigger-host.lykn`; exit 0.

Intermediate source iterations had ordinary parser diagnostics while the form boundaries were being repaired. The final focused check and normal build above apply to the exact final source hash. One attempted help invocation had a shell-quoting error (exit127); it did not run a gate. A previous `deno bundle` invocation is retained above as a network failure, not a pass.

## Git

Committed only `examples/htmx-v4-host/fixture/trigger-host.lykn` as `bcafed3a4eebf09d6028cc9f1bb522d5510e7337`, tree `3025d80a136c8862fb6a6a9a8510d3da208e194f`, on the prompted parent `a8b2521807f97278f910765136a98382e8960d68` (tree `d7d20050575ba3e8c8026d2e1bb40c681c3b362f`). Post-commit status is clean. Existing author and committer identity were read without changes.
