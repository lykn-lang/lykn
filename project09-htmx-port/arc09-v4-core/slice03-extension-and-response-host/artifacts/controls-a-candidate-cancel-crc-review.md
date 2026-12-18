# S03 A candidate cancellation CRC review

Date: 2026-12-18

## Disposition

Confirmed fixture defect in the stopped candidate ESM A run. Do not interpret its failed `restored` measurement as a product restoration failure. Return 4/5 is warranted for the assigned A fixture: its two cancellation click handlers write the same `disabled` property whose core restoration is under measurement. The stopped run is incomplete; it proves only the first candidate ESM cancel-false attempt and is not an acceptance pass.

## Frozen identities and evidence

The reviewed source is commit `8b75483d4c26658869a4c6a460ca8e404b333ab4`, tree `b05614c1db574f62453a7d59a43eaa57fdf48086`. The reviewed host source SHA256 is `adf2201c05e5711581760ad820be1a6ebbc913aeeb5a681e96be406dd1a7a865`; emitted host `/private/tmp/lykn-p09-s03-cc/controls-host17.js` SHA256 is `f07b92d04c67d78c66015f4965b8d5947822ea23688f638a6824fb21b2f936c1`. The existing check, compile and example-build logs are `controls-host17.{check,compile,build}.{stdout,stderr}` under `/private/tmp/lykn-p09-s03-cc`; the built JS was byte-compared to the emitted JS. This review does not authorize source edits.

Stopped candidate ESM primary trace: `/private/tmp/lykn-p09-s03-cdc.caBBlG/native-controls-candidate-esm-stopped/iab-trace.ndjson`, SHA256 `3c0032dc684d9af41f84c1cdac360c125e9c12790af717a53ea954f64b7e7e73`. Its actual raw five HTTP views are under `/private/tmp/lykn-p09-s03-cdc.caBBlG/native-controls-a-candidate-esm-stopped/`; `receipts.json` SHA256 `5e2f72698378f2e4136811372a6a23cef74d57c385679e0af0d26053ce5dce36`. The candidate run was stopped after one action. It had zero app attempts/arrivals and no console errors.

Calibration traces are upstream ESM `/private/tmp/lykn-p09-s03-cdc.caBBlG/native-controls-upstream-esm/iab-trace.ndjson`, SHA256 `5bb18ae945f260bdad056c9e52b9c00cc39ab947c0d0cba87af43efb2d774224`, and upstream classic `/private/tmp/lykn-p09-s03-cdc.caBBlG/native-controls-upstream-classic/iab-trace.ndjson`, SHA256 `1459ba71931298ff8ccaf1bbdf4b60431a399bf196e64b3bc21123382e5c108d`. Both contain the two cancellation cases and their later A cases; only their cancellation portions are affected by this source correction.

## Finding and source-grounded interpretation

In `examples/htmx-v4-host/fixture/controls-host.lykn`, both click handlers manually assign `disabled=true` before starting their asynchronous cancellation verifier (around lines 603–616). `verify-cancellation` waits 750 ms, reads the settled disabled state, and includes it in `valid`; after a successful read it manually assigns `disabled=false` (around lines 176–212). Those writes make the fixture an actor in the very property it claims to observe.

The stopped candidate trace records the actual order: `finally-request` count 1 and no tail/response; then `finally-restored` with `restored:true`; then the host's `native-cancel-click`; after 752.7 ms `cancellation-settled` reports `restored:false`, and the task correctly fails. The server raw receipt has zero attempts, arrivals, controls and ACKs. The evidence shows an accepted hook cancellation and core restoration before the fixture's own later disable write. It does not show a runtime restoration defect.

Both the upstream ESM and classic traces show `native-cancel-click` before `config-request`/`before-request`/hook/finally; their cancellation settlement readback is `valid:true`, `restored:true`, with one finally, no request tail or DOM before/after events, no response/raw capture, no abort, no app attempt, and a numeric timeout handle. The candidate's listener ordering differs, so the fixture must stop mutating the measured property and let the actual core lifecycle own it.

### Scheduling limits and handoffs

The observed listener order is real, but its cause was not isolated. In the pinned upstream request-finally code (`src/htmx.js` 623–635), `await ctx.extensionPromise?.catch(...)` executes even when the property is absent; the candidate runtime at `lib/htmx/v4-runtime.lykn` 855–860 awaits only when `ctx.extensionPromise` is truthy. That can change microtask scheduling; it is a plausible contributor, not proven causality. Also, candidate `initialize` at 1048–1058 immediately calls `process(document:body)` when ready state is not `loading`, and it runs at module tail; pinned upstream constructor lines 176–180 schedules `init` with `setTimeout` in that branch. That is another possible contributor, not proven causality. Do not claim scheduling parity or attribute the order uniquely to either difference.

The selected S03 cancellation witness requires the cancellation hook and context identity, absence of later hook/DOM request events and app ingress, exactly one finally, and settled core restoration. This stopped run observes those cancellation facts, but its final fixture validity is contaminated by the later property write. It does not demonstrate a product failure. Absent-promise yield behavior remains an S04/S10 handoff; initialization scheduling remains S09/S10. No runtime edit or scope waiver is part of this return.

## Scoped correction and replay matrix

Only `examples/htmx-v4-host/fixture/controls-host.lykn` should change for this return:

- Remove both cancellation click handlers' manual `disabled=true` writes.
- Remove both post-success manual `disabled=false` writes from `verify-cancellation`.
- Preserve startup enablement before a request and failure-only disabling in `task-failure`; they are not settled-success evidence and remain needed for the controls.
- Preserve the 750 ms elapsed-time read, all original predicates, event ordering readbacks and failure path. Do not weaken or replace the oracle.

After the corrected immutable source/emission is independently reviewed, rerun only the affected upstream ESM and upstream classic cancellation pair, each from a fresh page/process and actual zero baseline. Then run the complete candidate ESM and candidate classic A tranche from the first action; the stopped candidate ESM attempt cannot be resumed or counted as a pass. Keep all unrelated A cases and prior proof intact subject to frozen-byte applicability: upstream abort/rejection/cleanup cases and existing runtime/package/S2 proofs are not invalidated by this fixture-only change. Candidate ESM/classic full A evidence must be fresh because that candidate fixture has not completed A. B remains owned by its separate assignment. All eight S03 rows stay open until their full criteria are independently witnessed.

The archived failed attempt remains evidence: `/private/tmp/lykn-p09-s03-cdc.caBBlG/controls-a-freeze02-evidence.tar.gz`, SHA256 `f7e3c094df9bbbe7f4a450c68b02648fd800cd213508aeae47b45b3cbe8067c8` (gzip integrity check passed). Preserve it with the correction rather than replacing its trace.
