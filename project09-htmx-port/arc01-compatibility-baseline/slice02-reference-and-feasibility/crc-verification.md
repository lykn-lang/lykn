# Independent reference and feasibility verification

Luna/high reviewer `/root/htmx_baseline_review` reproduced the package and
failed-control checks in a separately copied workspace and reviewed Sol/high
coordinator browser receipts on 2026-12-13. Luna/high author
`/root/htmx_feasibility_cc` built the original fixture. The source pin was
Lykn release/0.6.x `2d0470ea3ecddfe63bad77eeb062815021bf7314`.

- HF-01 met. Inspected the in-app receipt for one native click, selected
  fragment, untouched sibling, zero decoys, the fixture message and terminal
  close after one physical connection. This is the coordinator's browser run.
- HF-02 met. Inspected the ESM and classic browser receipts and matching
  client hashes. Independently checked generated ESM and classic JavaScript,
  and confirmed that Deno rejects the prior invalid arrow callback. The
  original upstream/ESM server hash starts `846aee`. The later classic
  server hash starts `919fd2`. Evidence preserves both.
- HF-03 met for the Lykn/Deno staging path. Independent build/dist exited
  zero. The real staged Deno consumer resolved both entrypoints and the
  shared relative helper. Deno run on a separately staged package with a
  missing sibling failed with exit 1. Generated npm `package.json` exposes
  only root.
- HF-04 met. Independently reproduced resolver counts 1, 3 and 4 including
  the consumer, actual bundles, retained bodies and all three runtime outputs.

The arc browser gate initially remained open because the changed-expectation
check was missing from the submitted receipts. The reviewer then reran the
comparator and observed true/exit 0 for the recorded fragment and false/exit 1
when changing just its expected value. Browser actions were inspected from the
actual receipts. The changed-expectation, package and compiler checks were
independently reproduced.

The [closing report](closing-report.md) and [reproduction recipe](artifacts/reproduction.md)
carry the evidence to the arc with explicit boundaries on browser coverage and
distribution. The reviewer confirmed the observed mechanics are sufficient
for Arc02 under the existing source and package direction.
# CRC failed-review addendum: HF-02 native interop candidate

Review status: **HF-02 remains open; iteration01 candidate is not accepted.** This is a reviewer-owned record in isolated scratch, not a fixture change. Authority: S02 issued `cc-prompt-iteration01.md` at planning commit `b3c0bf3aeb40ef339deb06b8baa75f2c2d8d3cfc`; candidate source/generated/server packet: `/private/tmp/lykn-p09-v4-s02-cc.20261216`, native served freeze manifest `native-served-freeze-manifest.sha256` (31 paths; manifest SHA-256 `c10edcdbd0881eab87392867ee9e5512bde9f8a9fe238498984bd610931c4266`). Relevant current HF row is HF-02, native browser interop. No frozen candidate file was modified by this review.

## Discriminating runtime result

The real IAB run used a fresh visible Chrome 158 tab on macOS, clicked `Run references and mutation` once, and observed no trace; browser console reported `TypeError: "references" is not a function` at generated `native-interop.js:137:39` (`2026-12-16T15:53:37.547Z`). The actual `/interop/receipts` response was `{}`. The four top-level registration expressions generated malformed calls (`document.getElementById(("references")(), "addEventListener", ...)`, likewise callback/abort/stream), so none of the specimen controls registered and no specimen ran. This is a real candidate failure, not evidence for any behavior claim. The root-owned exact browser receipt/console packet is the primary artifact for this observation.

Frozen source `source-workspace/fixture/native-interop.lykn:163-174` supplies the bad registrations: each treats the literal ID as a zero-argument function and passes the remaining arguments to `document.getElementById`. Corrective direction for CC: bind each real button node using the source-supported `bind-node` form, then explicitly bind its native `addEventListener` method to that node with `js:bind`, following `test/fixtures/htmx-browser/process-esm.lykn:5`, `docs/guides/01-core-idioms.md:360-362`, and `test/surface/js-interop_test.lykn:21-28`. This is guidance only; CRC did not author or apply a fix.

## Contract gaps visible in the frozen source

- Abort path: `native-interop.lykn:83-119` gives only the held-entry polling loop a 10-second deadline. The pending fetch, abort observation, POST release, receipt fetch, and logging have no bounded completion path. Gate release occurs in success and timeout branches, not an outer `finally`; an exception before either branch's POST may strand the server gate.
- Stream path: `native-interop.lykn:130-161` awaits the fetch, each reader read, and first-chunk acknowledgement without deadlines. `server.lykn:3-4, 52-59, 70-88` creates held/stream promises resolved only by client POSTs and awaits them without a server-side timeout. The stream consumer records bytes but does not assert first chunk `[195]` before acknowledgement; `bodyLocked` is recorded only after `releaseLock`, so there is no before/after lock observation.
- Receipts: `server.lykn:1-4, 42-90` uses a fixed-key `Map` with sparse values and returns `Object.fromEntries`. It has no request identifiers, timestamps, or explicit sequence/order record; the abort receipt lacks status/trace linkage, and stream writes/ack lack IDs/timing. Insertion order is not a substitute for the prompt's explicit receipt fields. Strengthen the real receipt contract rather than infer timing/order from key order.
- Server launch record `native-server-run-record.md` shows the actual command omitted the fixture's original `--config ./project.json` and narrowed `--allow-read` to `target/lykn/build/htmx-fixture/native-interop.js`. Preserve this recipe deviation and use the intended explicit config plus only needed read paths on re-entry. Since this candidate has no imports, do not attribute the malformed registration or browser failure to the config omission.

The prompt requires bounded explicit waits and cleanup/release even on failure, plus receipts that can discriminate event order. These are independent re-entry obligations; the observed happy-path outcome is none because the page wiring failed first. No claim is made that browser visibility defaults or upstream htmx behavior were tested by this failed run.

## Re-entry required

Issue a corrected candidate and freeze its exact source/generated/server packet. Then independently verify compilation and the intended server invocation, and have root rerun the native controls in a fresh browser session. Require actual receipts for each specimen, with bounded waits, unconditional cleanup, and explicit request/event identity and order. Keep per-specimen outcomes separate; a control registration success alone does not close HF-02. Do not reuse `{}` or the failed console result as positive evidence.
