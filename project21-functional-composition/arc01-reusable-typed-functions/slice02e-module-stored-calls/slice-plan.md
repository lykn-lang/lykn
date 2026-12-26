# S02e — exact stored calls in module expressions

**Status** — closed at `72d9a31c11f9f20fe49f2b92927ad72bfa254110`; see
[close](closing-report.md) and [independent verification](cdc-verification.md).
This slice opened after [both CI runs](../artifacts/release-48c6660e.md).
Duncan selected Autonomous Mode, Sol 6.1 High CDC directing and independently
reviewing Luna 6 High CC. Initial worktree was codex/p21-a01-callbacks at
48c6660e; the final source pin is above.
Lead owns Git, full checks and higher-scale review. No new release push.
Parent [ST-02](../slice02-stored-function-signatures/ledger.md) and
[RF-02](../ledger.md) were held at entry. Final independent cumulative
disposition is in this slice's verification; lead owns higher-record updates.
Returned closures remain a separate subsequent assignment.
The initial preparation made no compiler changes.

## Why this needs its own check

```lisp
(bind (:function (:number) :number) step (fn (:number n) (+ n 2)))
(? false 42 (step "tea"))
```

Changing only the last line changes the diagnostic on d1c82ab8.
Native check, checked compile and stripped compile accept this selected
invalid argument. The checked program throws. With assertions stripped,
it runs to completion. Both JS compilers reject the call. Make the
condition true, put the expression in a module `bind`, and **all four**
accept the invalid skipped call. Put that same conditional in a
`console:log` call or an ordinary function and all four reject it.
The old six LS-05 observations are still fixed.

[Evidence](../artifacts/ls06-composition.md) ·
[Inputs, outputs, scorer and original failures](../artifacts/ls06-composition.tar.gz)
· [Acceptance](ledger.md). Baseline is the release d1c82ab8 and the
teaching-only successor 48c6660e. Verify a fresh checkout and recheck
the release tip before assignment.

## Design for a small repair

An exact call has an argument and arity obligation wherever it occurs in
executable source. Condition selection determines result and effects.
It cannot excuse a bad call. Keep three operations distinct.

1. Use the live lexical environment at the point of use. Native
   `crates/lykn-lang/src/analysis/parametric_construction.rs` dispatches
   initializers and host calls separately. Inspect the remaining surface
   variants before the default invalidation and follow
   `check_stored_function_uses`, `check_initializer` and `infer_if`.
   Extend the existing use check at the missing entry points. Preserve
   binding roles and local shadowing. Do not seed a second module walk
   with the facts at end of file.
2. In `packages/lang/expander-core.js`, inspect the module initializer
   path that skips `checkValueTree` when inference obtains a fact.
   A known result for the selected path need not cover the other path.
   Validate missing uses in the incoming environment. Keep already
   visited calls single, including their diagnostics and effect handling.
3. For a statically skipped path, check uses with isolated facts and
   discard its effects, returns and mutations. Preserve each reachable
   path's outgoing state. Carry the LS-05 scoped-let and opaque-host
   controls along with alias, quote, shadow, local and ordinary-result
   controls. Add a nested condition and a generic neighbour. If other
   callable or module policies are needed, separate them first.

Use the existing product test homes, refresh the embedded compiler when
the public source changes and compare fresh native and staged builds.
Use Lykn for additional probes, scorers and orchestration. Retain baseline
and failed attempts. Include checked, stripped, Public and browser results
and native check independently. A one-route failure cannot stand in for
the others. Require independent review and [all checks](ledger.md).
Lead owns Git and full gates. Retain the same CDC/CC split at assignment.

## Execution and evidence history

The initial assignment is [cc-prompt.md](cc-prompt.md), issued after the
lead confirmed exact-SHA green hosted runs 51868157154 (language) and
51868163329 (Book). Source baseline is clean 48c6660e on the existing
callbacks task branch. CC owns task source edits, task Cargo/build/staging
until product freeze. CDC owns this slice's prompt, ledger, independent
review and disposition; the lead owns Git, full/release/size gates,
1,560-record comparison and higher-scale records. Do not close MC-04
before the lead supplies committed citation and source pin.

Durable supporting outputs belong in `artifacts/`: `cc-execution.md`
records CC intake, changes, focused tests and retained attempts. It serves
independent review and the later close; CDC evidence will retain distinct
independent observations rather than replacing CC's results. Generated
tools/fixtures/logs remain in ignored task `target/p21-cc/s02e` and
`target/p21-cdc/s02e` until the lead's durable archive. All new tooling is
Surface Lykn. No Python execution is permitted.

Substantive correction count starts at zero. Preserve each issued initial
or numbered correction prompt and every failed/retried observation. The
framework's five-iteration repair boundary applies; escalate before a
sixth substantive correction instead of silently renewing the loop.

The current assignment includes [iteration01](cc-prompt-iteration01.md), a
lead-supplied ordered/effect witness supplement. It adds no product scope and
is not a substantive correction; the count remains zero. The initial prompt
is preserved. This supplement makes the existing MC-03 incoming/earlier/later,
module-do, shadow and mutation obligations executable without widening the
known grouped scalar proof boundary.

[Iteration02](cc-prompt-iteration02.md) is substantive correction 1: lead
preview reproduced quote/unrelated generic-value enrollment and changed native
host diagnostic order despite a green 320-row intended matrix and unchanged
1,560 historical records. The repair must use exact-use-only checks and isolate
skipped global state. Original failures remain retained; all acceptance rows
remain open, with MC-04 also awaiting committed pin/citation and lead gates.

[Iteration03](cc-prompt-iteration03.md) adds paired normal-argument proof
witnesses within correction 1; it is not another substantive correction.
Identity/choice/nested-call/let/fn-shadow successes and math/contextual-conflict
rejections must use existing exact invocation semantics, not a second inference
algorithm. The correction count remains one.

The lead then reproduced ten JS shape mismatches on narrowed preview patch
`19908bcb` (review1): valid identity/choice/fn-shadow paths rejected and
math/contextual-generic diagnostics diverged. This confirms a substantive
invocation-proof regression, so the **current substantive correction count is
two**. Iteration03's earlier anticipatory count remains preserved rather than
rewritten. Its existing normal-invocation repair is now a required correction
against reproduced evidence. `in-order` may add the distinct skipped 2:35 arity
error after the retained 2:28 wrong-input diagnostic; that is new use coverage,
not duplicate checking of one site.

[Iteration04](cc-prompt-iteration04.md) is substantive correction 3, authorized
after first-freeze match lexical review and lead reproduction. Public/browser
accepted bad direct/alias/guard calls using an outer shadowed fact, missed a
selected guard use and falsely rejected a bound callee; both use-only paths
also lost proved numeric payload positives. Payload is explicitly in scope.
CC task source/Cargo/staging ownership is reopened until a new freeze. Retain
first-freeze green matrices, full check and size as historical evidence.
The current substantive correction count is three; all four rows stay open.

[Iteration05](cc-prompt-iteration05.md) preserves in-flight wrapper witnesses
for correction 3's general guard obligation. Lead directed their resolution
within the current correction before freeze; the substantive count remains
three. No operator whitelist or duplicate operand checking may stand in for
semantic executable-tree handling.

[Iteration06](cc-prompt-iteration06.md) is substantive correction 4. The next
freeze preserved named payloads but rejected already-proved inline numeric
constructor subjects on all routes when skipped. Lead authorizes existing full
subject inference on scratch facts and paired string/selection controls, with
no further expansion beyond the established populations. The prior full gate
also stopped on Rust formatting after a build-before-format provenance gap.
CC owns the reopened task window and must format/check before final build/stage.
The current count is four; all four acceptance rows and final gates stay open.

## Boundary

No widening policy change (D-2612-EXBR), factory proof, generic expansion,
new syntax or import semantics. No budget change. Keep NE-C05 and the
known ordered module observations separately identified. Return to
parent acceptance with explicit dispositions. Any future promotion
requires its own release check.

## Closure and version history

- 2026-12-26 — Close all four S02e rows after four preserved substantive
  corrections, independent final reproduction and lead committed/full/citation/
  size/replay/Book receipts. Source pin is 72d9a31c, unchanged reviewed patch
  a6b0486f. Existing teaching stays intact; no new API, syntax or budget change.
  Known GRPF, QVAL, EXBR, NE-C05 and Book BK29 boundaries remain separately
  dispositioned. Return cumulative S02 proof to lead, with no release or next
  slice authorization from this close.
