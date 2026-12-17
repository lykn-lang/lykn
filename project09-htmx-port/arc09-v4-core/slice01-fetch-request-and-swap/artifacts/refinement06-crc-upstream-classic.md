# Independent CRC note — upstream classic calibration (41bd)

Reviewed 2026-12-17. Scope: reconcile the root-owned native upstream-classic primary and its native `/receipts` final JSON for candidate fixture commit `41bd5482acf177c166fe064455b5f02a6499436a`. This is an independent artifact review only; I did not access the browser, probe the service, or alter source or planning records.

## Artifact identity

- Primary: `/private/tmp/lykn-p09-a09-s01-iab41.4xipc8/primary-41bd-upstream-classic.md`, SHA-256 `c3bea535a027bec70b7faf6543c30c8c9f15f72d8d8f8f664a0e28e9753f4730`.
- Native final JSON: `/private/tmp/lykn-p09-a09-s01-iab41.4xipc8/upstream-classic-final.json`, SHA-256 `6063280da30262edae3da222e0e0b99d023d1096af3c51d302beea33d5757a88`, 52,984 bytes.
- Both match the exact hashes supplied with the handoff. JSON run id is `f68de670-3657-42d9-b65f-099ad54e7435`; page URL selects `mode=upstream-classic`.

## Reconciliation

The JSON records 14 application entries, 14 completions, and 17 ACK records (sequences 0–16). All ACKs have `httpMatched: true` and empty mismatch arrays; actual ingress deltas sum to 14. The three zero-ingress ACKs are the config cancellation, before-request cancellation, and labeled detached-source check. The first two have their expected cancellation records; the detached check has no request event snapshot, as expected for the separate `/ack` completion. The 15 request-finally snapshots and two cancellation-phase snapshots have cleanup witnesses showing both the control and indicator released. The 14 application entries match 14 completions. This reconciles the primary's key receipt and cleanup counts.

The primary additionally reports 143 lifecycle events, 117 context-bearing events with zero strict identity mismatches, 15 source finalizations, correct per-case phase order, and no console warnings/errors. These event-trace and console totals are asserted by the native primary; they are not fields in the final JSON's bounded ACK snapshots, so I do not represent them as independently recomputed from that JSON. The JSON's 17 ACK snapshots show no explicit `sameCtx:false` or `sameRequest:false`; the detached ACK lacks an event snapshot and is not a mismatch.

## Finding and limits

**Upstream classic calibration: PASS, consistent across the native primary and final JSON.** The evidence supports the vendor-control run on the identified served bytes. It does not exercise the candidate Lykn runtime, close any runtime requirement (RF), or constitute all-mode acceptance. Candidate-classic was released separately to root under the existing guard; this reviewer did not inspect or probe it. Other modes remain required before any all-mode verdict. Keep the prior failed 58f and 0715 evidence intact.
