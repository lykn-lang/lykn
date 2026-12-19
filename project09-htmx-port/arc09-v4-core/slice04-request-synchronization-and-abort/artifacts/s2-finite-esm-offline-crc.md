# S04 retained current ESM S2 and finite evidence CRC

Scope: offline reconciliation of retained files only. No browser, server, network, source, or native stimulus was run for this receipt. All RF rows remain OPEN; this is not S04 acceptance.

## S2 current ESM: retained actual data checked by Surface Lykn

Inputs are the actual retained files under `/private/tmp/lykn-p09-s04-esm-regressions.Zr7SwgcA/native-s2/`. The parent primary is `/private/tmp/lykn-p09-s04-s2-esm-iab-primary.md` (SHA-256 `98cc0ab44a104d8679a586e2315f3b833df53971634531fac62cfa44ffbc0b88`). It records 44 native actions across four documents, eight known assets, all-40-file manifest guard, empty pre/post counts, listener PID/session/port, and the initial selected-target helper misclassification plus fresh exact-DOM reread without repeating the action.

I copied the actual default/full, default/count, final/full, and final/count JSONs into the owned reader input directory and copied the existing strict one-mode Surface Lykn reader. The copied reader changes only its root path, mode literal, and the four actual ESM run IDs; it retains its original assertions. Source SHA-256 `09eb4931e553624dfd847c728e363be3e065cc4f102cbec058e02a6b65b47ab8`; compiled JS SHA-256 `42008ce19d4652d83ee92b0da6a0658cac25ebb3cdf391d3856ad7970987db8c`. Compiler `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn` SHA-256 `ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`.

Actual argv, cwd `/private/tmp/v4-a09-s04-s2-esm-crc/reader`, output paths, and exits:

- `lykn check /private/tmp/v4-a09-s04-s2-esm-crc/reader/inspect-s2-esm.lykn` → exit 0; `23 top-level expressions`.
- `lykn lint /private/tmp/v4-a09-s04-s2-esm-crc/reader/inspect-s2-esm.lykn` → exit 0; no lint findings.
- `lykn compile /private/tmp/v4-a09-s04-s2-esm-crc/reader/inspect-s2-esm.lykn --output /private/tmp/v4-a09-s04-s2-esm-crc/reader/target/inspect-s2-esm.js` → exit 0; two unused-binding warnings (`validate-mode`, `count-by-delta`) retained in compile stderr.
- With `DENO_DIR=/private/tmp/v4-a09-s04-s2-esm-crc/deno-dir`, `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --allow-read=/private/tmp/v4-a09-s04-s2-esm-crc/inputs/candidate-esm /private/tmp/v4-a09-s04-s2-esm-crc/reader/target/inspect-s2-esm.js` → exit 0 on Deno 2.9.6; stderr empty.

The real reader validated default 30 entries/completions and 39 ACKs (9 zero-delta, 30 one-delta), then final 33 entries/completions and 43 ACKs (10 zero-delta, 33 one-delta). Exact cumulative prefix equality held for the 30 default entries, completions, and 39 ACKs. It validated profile groups: prefix run `3d7268f0-6c8c-4cdf-a2bc-b6f4e9a07907` has one entry and two ACKs (including detached continuation, delta zero, detached before/after entry count 31); no-inheritance `91fcc777-f193-497d-b522-1a6d9c7b1ee1` and append `d2e24ddb-20d8-4641-86db-beabcc530335` each have one entry/ACK, correct query/header readback, and the ordered run groups. It also checked ACK sequence/order, HTTP match, no mismatches, observer/phase predicates, status 418/204, multipart payloads, and empty held-partial receipt maps. Run stdout SHA-256 `de73dcc263cbbc70da0b9386cfb7ad166947ebb094f096039fd4036f78b3413c`; run stderr SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`. The exact full input hashes matched parent-retained values: default `1cae29343ad757803ce0334e9d3ace77c9259ab550b9fe3a027b13c6379a7708`, final `b86375f4b6ef1a5ad8eef19ef91d8aeb1b580dbd2b5a29ae4a2828b0d96a9cf6`.

This validates the retained raw JSON semantics against the reader's stated predicates; it does not independently validate browser actions or HTTP capture authenticity. Those are separately represented by the parent native primary and retained guard/capture artifacts. I did not rerun or alter the action-30 stimulus.

## Finite current ESM: retained final health and receipt readback

Parent primary `/private/tmp/lykn-p09-s04-finite-esm-iab-primary.md` SHA-256 `17dfbdfa0d7c397051abc942e602d9b76ab8624208e8daa04a820d6c344ea1d0` records the one-click native sequence, actual request context/raw response and timeout, >500 ms first content with un-aborted signal, held/restored resources, release/finally, second/empty frames, and ended close. The independently retained final server health file hash is `a704de0c4dab2b5e9683aaceb968b0551cf96196a54e33c07c0e6853b5f70c21`; it reports `ok:true`, one stream and one ingress. Final receipts hash `b911c9d5af04f4d629bfc277a2484e4e70432e6def36d0c8c35111e9c3ce25b8`; it records exactly one matching POST `/stream?runId=native`, body `probe=finite-post`, expected form content type, accept and `HX-*` fields, and ordered accepted stages `first`, `release`, `second`, `empty` at sequences 0–3. Final stream state is finite, stage 5 / done, all four ACKs, not cancelled, closed, not timed out, not failed, no errors.

This is a readback of the actual server snapshot, paired with the separately attributed browser observations in the primary. The snapshot alone does not establish timing or DOM restoration. The process/port retirement and post-stop manifest comparison are recorded by the primary/coordinator lane, not independently replayed here. This does not address the previously qualified S03 response binding deletion limitation.

## Disposition

The retained S2 ESM and finite ESM evidence is internally consistent with their bounded claims above. No source change, native rerun, whole-host build completion, timing batch, or RF closure is implied.
