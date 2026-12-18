---
project: project03-language-evolution
arc: arc04-qualified-adts
slice: slice12-public-adt-exports-and-declarations
status: closed
version: "1.7"
depends-on: [slice11-local-qualified-nominal-activation]
---

# Explicit public ADT exports and declaration staging

2026-12-17. The Operator approved the explicit producer and bounded
staging work in
[the transition proposal](../slice11-local-qualified-nominal-activation/artifacts/legacy-to-v1-transition-proposal.md).
Sol 6.1 High coordinates and independently verifies. Luna 6 High
authors the implementation. Strictly no Python execution or authoring,
including scratch, test edits and tooling. The initial endpoint
was private implementation, real consumers and paired Book
verification. The operator later authorized promotion.

The source task branch is `codex/s12-public-adt-exports`. Baseline
`972b49f2068d32a1d70376582dd60bb5bd279ef9` contains the exact ten
Slice 11 source commits replayed privately on the original release
`22c7a0707025fe97b8d7dc5dbedd6f54acf18da2`. The Book task started
from then-current main `a1c11e927de6c3411c1ceef66555f83dda399af7` on a
separate private task branch. The previous Slice 11 source and Book
branches remain available for their original handoff. Planning stays
in its established worktree.

## Outcome

A top-level strict Source `(exports (type Outcome))` explicitly
publishes one exact local type as the
[S01 v1 namespace, token and per-case ESM bindings](../slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md#runtime-abi-and-precise-typescript-declarations).
Native declaration output and staged package declarations describe
the same nominal values. Existing bare and inline exports retain
their supported behavior. Cross-module compile-time owner resolution,
reexports and loader graphs retain their Arc06 owner.

## Delivery and evidence

[The implementation assignment](cc-prompt.md) separates native
compiler/JS/DTS, Public/browser plus mirrors, package staging, and the
paired Book. The real package matrix covers direct and installed
consumers, root and subpath, legacy, repeated staging, and removed
or replaced source. See [the ledger](ledger.md) for acceptance.

An independent executable check identified duplicate namespace exports
and escaped ABI-name collisions. [Correction 01](cc-prompt-iteration01.md)
uses the emitted identity rules and reruns both native and Public routes.

The first composed gate exposed factory declaration scope capture.
[Correction 02](cc-prompt-iteration02.md) preserves the public
case type in the presence of a same-named constructor field.
[Correction 03](cc-prompt-iteration03.md) aligns captured references
with the emitted public type spelling.

The operator approved a temporary 90 KiB (92,160 gzip bytes) cap.
Measure the exact candidate with the official gate and keep the
DD-37 comparison. The approved export contract continues to govern.

## Private verification

The [verification receipt](artifacts/s12-verification.md) records the
accepted private implementation at compiler `e1fc54a0` and Book
`2b583dd`. PE-01 through PE-04 pass.

Policy commit `ef805d88dbad62743687c6447979e8969a1d1b10` changes
the cap and its documentation. On macOS arm64 with pinned Deno
2.7.7, `make bundle-size-check` passed at 85,902 gzip bytes
with 6,258 bytes of headroom. The old gate rejected the same
299,897 minified and 85,902 gzipped bytes in the same checkout.
The DD-37 reference remains 27,906 gzip bytes in this run.
This was the private checkpoint before promotion.

The [retained-dependency audit and proposal](artifacts/browser-retained-dependency-audit.md)
record the prior 80 KiB gate and identify shared Source compiler growth.
The real-browser fixture and inspection-only experiment await approval.

## Published close

The compiler is on `release/0.6.x` at `89b1ad72` and the Book on
`main` at `56ccd982`. The exact hosted compiler jobs, deployed
lessons and EPUB are in the [promotion receipt](artifacts/promotion.md).
All five rows in the [ledger](ledger.md) are verified.
See the [closing report](closing-report.md) and
[independent verification](cdc-verification.md).

## Private verification

The [verification receipt](artifacts/s12-verification.md) records the
accepted private implementation at compiler `e1fc54a0` and Book
`2b583dd`. PE-01 through PE-04 pass.

Policy commit `ef805d88dbad62743687c6447979e8969a1d1b10` changes
the cap and its documentation. On macOS arm64 with pinned Deno
2.7.7, `make bundle-size-check` passed at 85,902 gzip bytes
with 6,258 bytes of headroom. The old gate rejected the same
299,897 minified and 85,902 gzipped bytes in the same checkout.
The DD-37 reference remains 27,906 gzip bytes in this run.
The size criterion passes locally. Hosted CI and promotion are held.

The [retained-dependency audit and proposal](artifacts/browser-retained-dependency-audit.md)
record the prior 80 KiB gate and identify shared Source compiler growth.
The real-browser fixture and inspection-only experiment await approval.

## Version history

- 2026-12-17 v1.7. Close Slice 12 after verifying the exact release,
  Book deployment and compiled package consumer.

- 2026-12-17 v1.6. Record the approved 90 KiB cap, the passing local
  official gate, and the promotion hold.

- 2026-12-17 v1.5. Record the retained-dependency measurements and the
  bounded experiment proposal. PE-05 and promotion remain open.

- 2026-12-17 v1.4. Record the independently verified private compiler,
  real package consumers and paired Book. Keep the browser criterion
  and promotion open.

- 2026-12-17 v1.3. Capture the strict TypeScript failure for resolved
  public types whose source names require JS conversion.

- 2026-12-17 v1.2. Record the real constructor declaration shadowing
  failure and issue the focused native declaration correction.

- 2026-12-17 v1.1. Record the independently reproduced emitted-name
  collisions and issue a focused correction.

- 2026-12-17 v1.0. Open the approved producer and declaration staging
  implementation with the current private source and Book baselines.
