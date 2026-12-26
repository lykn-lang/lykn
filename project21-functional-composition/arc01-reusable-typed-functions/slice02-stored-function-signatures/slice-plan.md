---
project: project21-functional-composition
arc: arc01-reusable-typed-functions
slice: slice02-stored-function-signatures
status: closed
version: "1.4"
---

# Precise stored function signatures

## Current disposition

The [S02e review](../slice02e-module-stored-calls/cdc-verification.md)
and [lead replay](../artifacts/s02e-composition.md) close ST-02 at
72d9a31c on the callback branch. [All six rows](closing-report.md)
are met. Integration and S03 remain separate.

## Earlier hold

The [LS-06 teaching review](../artifacts/ls06-composition.md) covers
source 48c6660e and Book bce682b. The [independent review](cdc-verification.md)
and [lead comparison](../slice02e-module-stored-calls/slice-plan.md)
leave ST-02 open. Native admits a selected invalid module call and
all four routes admit skipped invalid calls in module initializers.
See D-2612-MCAL and the [interim retrospective](retrospective.md).
Complete S02e and replay the cumulative gates before parent closure.
The original prompts below retain their historical scope.

## Original scope and budget

The [temporary budget decision](../artifacts/ls04-amended.md) now governs
ST-06. Duncan approved 120 KiB after the last focused size trial missed
the previous 112 KiB cap by 46 bytes. Earlier measurements and decisions
below describe their original checkpoints. Keep the hard gate and review
the budget at Arc01 close or before any additional increase.

Make a precise ordinary stored lambda usable on native/Public/browser, with
checked input/result evidence that survives stripping. Prioritize the common
top-level binding. The lead's [stored-signature design](../artifacts/stored-signatures.md)
and [finite-offset scope](../artifacts/offsets-and-scope.md) govern interpretation.
Preserve the original observations; a broad function guard does not justify
precise narrowing. Returned-function/factory proof stays S03.

## Preflight and ownership

Duncan's Arc01 Autonomous Mode and explicit model assignments continue: OpenAI
Sol 6.1 High CDC manages and independently verifies OpenAI Luna 6 High CC.
The lead owns architecture, Git, full gates, integrated replay and arc records.
Source is `/Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks`, branch
`codex/p21-a01-callbacks`, clean source `f388e1494be9c30079b9d1a3f6e1eda2deccc0ed`.
Planning remains the dedicated `planning` worktree. Book main `34fc767` is
read-only. Current assignment is `cc-prompt-iteration01.md`, continuing the preserved
`cc-prompt.md`; CC `/root/fp_cdc/fp_cc` is
reactivated, retaining approved model/settings and prior common intake.

CDC owns this slice's planning only. CC owns the narrow source paths in the
prompt and `artifacts/cc-execution.md`. No Git mutation, cleanup, remote action,
other slice or model change. All helper/validator/orchestration logic is Lykn;
no Python execution or parity exception. S01's [authority/tooling constraints](../slice01-callback-expression-bodies/cc-prompt.md)
remain the common policy; S02's own scope/path list replaces S01's.

## Design and source-grounded route

Public `validateParametricTypeModule` currently exits before ordinary exact
slots, and its top-level function-bind branch specializes named generics only.
Reuse `parseType`, `sameFact`, `inferExpression`, local and instance call paths:
activate validation for real exact annotations; prove initializer first; retain
one exact fact under lexical binding identity; then lower the annotation to the
existing function guard. Reuse local binding classification/lowering where
needed, without making ordinary functions universally subject to inference.

Native `check_initializer` currently omits the missing-evidence error for exact
`TypeTerm::Function`; preserve existing conflicts and reject unsupported/opaque
or broad initializers at the exact binding. Keep generic specialization intact.
Finite captured offsets require the actual immutable finite initializer and
correct scope, not merely `:number`; infinities remain valid `:number` values.
Unknown, reassigned, shadowed or nonfinite offsets cannot supply that proof.
Use the existing finite-literal arithmetic proof with narrow source provenance.

Nested local slots and known exact-slot calls used under ordinary return
annotations are separately tracked in ST-04. Try existing paths only. If they
require broader ordinary analysis or material prerequisites, stop affected work
and return a failing witness and bounded recommendation; no implicit deferral.

Browser baseline is 114,627 gzip bytes against 114,688 bytes. Measure the first
functional change early using the lead's pinned command in the prompt, and
retain exact size/warnings. Reuse existing logic for genuine savings; do not
alter metrics, cap, dependencies or unrelated code. Over-cap work requires lead
review before further expansion. Final pinned measurement is lead-owned.

## Verification, readiness and closing

[Ledger](ledger.md) maps the exact oracles. Extend existing product regression
homes, use actual native/Public/browser outputs and compile-time diagnostics,
not negative exits alone. Helpers and any new observer are Lykn. Keep baseline,
failed attempts, five-cycle correction limit and real denominators in
`artifacts/cc-execution.md`; this artifact serves intake/reproduction, not a
new validator. Scratch: CC `target/p21-cc/s02`, CDC `target/p21-cdc/s02`.

CDC author inspection covered validator early exits, exact-bind specialization,
type parsing/equality, callback inference, arithmetic/local traversal and
existing call checks; native initializer/inference/return/slot-call paths and
existing parametric regression tests. JS type-discipline ID-10 (dual `+`) and
ID-29 (boundary proof) require finite provenance before claiming numeric output;
shadowing guidance supports lexical identity. Existing framework/Rust/testing
guidance carries forward. Consequential choices and falsifiable controls are
in the prompt; no broad arithmetic or inference policy is delegated.

Lead runs full `make check`, committed citation check, 144 original observations,
additional controls and final pinned bundle measurement. Coordinate source/test
freeze and bin use before those gates. CDC checks actual diff and independently
reproduces focused claims. Close with row walk, review and retrospective, bubble
RF-02 and any prerequisite to the lead. No S03 advancement without reactivation.

## Assignment history

| Date | Assignment | Status | Next owner |
| --- | --- | --- | --- |
| 2026-12-23 | `cc-prompt.md` | Initial S02 assignment prepared on `f388e149` | CC |
| 2026-12-23 | `cc-prompt.md` | Original `/root/fp_cdc/fp_cc` reactivated; readback complete, test-first Public failure captured | CC |
| 2026-12-23 | Early size gate | Functional Public near variant 114,734 bytes, 46 over cap; Public implementation frozen, no source commit/release. Lead independently confirmed and seeks Duncan's size-policy decision. | Lead/Operator |
| 2026-12-23 | Native continuation | Lead explicitly directs native missing-evidence and immutable finite-literal capture work, reassignment/shadowing tests and test hardening while Public is held. | CC, independently verified by CDC when stable |
| 2026-12-23 | `cc-prompt-iteration01.md` | Duncan keeps112KiB and approves focused size-refactor route if full candidate needs it. Lead lifts Public authoring hold: finish functional S02, measure and freeze; no over-budget promotion. | CC, then lead for refactor scope |

## Preserved early cost hold and current authorization

The accepted S01 current-source baseline is 114,627 bytes. The measurement
script's 27,906-byte fixed DD-37 reference is a different historical baseline;
there is no discrepancy and neither reference nor metric was changed. Initial
functional Public cost was 114,873 (lead). Subsequent narrow variants measured
114,758 and 114,726 (CC), 114,743 for a hasTypeForm variant (lead), and 114,734
for the final scoped consolidation (CC, independently confirmed by lead).
All over-cap attempts remain failures, not acceptance. Existing astring
conditional-order warnings remain visible.

The early hold stopped Public expansion pending an Operator decision; native
work continued independently. Duncan then explicitly chose **“Keep 112 KiB and
open a focused compiler-size refactor if the full candidate needs it
(recommended)”**. The lead lifted the authoring hold and directed the preserved
continuation prompt: finish the full functional S02 candidate, measure, then
freeze. The hard cap still blocks acceptance/promotion. The lead owns any
focused refactor scope; no continued byte-chasing, cap change, silent scope
reduction or over-budget source commit/release is authorized.

The lead's [frozen Public near-variant evidence](../artifacts/s02-early.md)
identifies the staged expander digest, patch/replay packet and 23 passing product
tests. Its two staged JS routes match 58/60 top-level observations and 2/12
local/ordinary-body observations; the other positions and three aside inputs
remain explicitly unaccepted. Native was still the S01 binary for that replay.

## Version history

- 2026-12-25 v1.4 — Close S02 after module and match replay at 72d9a31c.
- 2026-12-25 v1.3 — Retain ST-02 and prepare S02e after the teaching review.
- 2026-12-24 v1.2 — Record the amended temporary size limit after S02d.

- 2026-12-23 v1.1 — Record Duncan's unchanged-cap/focused-refactor decision and
  lead's authorization to finish functional S02 before the next size gate.
  Preserve the early hold and all cost attempts; issue continuation01 without
  resetting correction budget or extending compiler/module authority.
