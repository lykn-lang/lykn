---
project: project21-functional-composition
arc: arc01-reusable-typed-functions
slice: slice02-stored-function-signatures
status: active
version: "1.0"
---

# Precise stored function signatures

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
read-only. Current assignment is `cc-prompt.md`; CC `/root/fp_cdc/fp_cc` is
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
