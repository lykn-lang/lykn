# CDC independent verification — current verdict: changes requested

Reviewer `/root/cdc_tail_try`, separate from Sol CC, 2026-12-14. Reviewed source
801524449018ee37297a84f78412ff5a372a5185 against frozen e4d431b7; source clean.
Current semantic contract is the original prompt plus approved iteration02;
iteration03 only authorized CC's canonical report. No source repair by CDC.

## Reproduced positive evidence on80152444

- Read all canonical compiler deltas, private lifecycle module, source guide
  deltas, tracked runtime/macro fixtures and Lykn regression tests; compared
  source boundary/diagnostic/native/public consumers. Remaining mirror/complete
  delivery review will finish on the repaired candidate.
- Actual Deno2.9.6 and task binary; independent focused suite4 passed0 failed
  in a NEW owned XDG embedded cache. Log/source outputs under task
  target/cdc-tail-try-review/. All3 actual cold-materialized compiler files
  cmp0 against canonical classifier, expander and deferred-body module.
- Independent `make check` exit0 on80152444, all native/public/Lykn/docs gates;
  raw log target/cdc-tail-try-review/make-check.log ends All checks passed.
  This is reproduced evidence for that revision, not future repaired source.

## Blocking finding CDC-01 — new tail adapter input slice can panic

Actual local fixtures, stdout/stderr preserved under owned CDC target prefix:

```lykn
(func malformed :body (try 1 (catch)))
(func malformed :returns :number :body (try 1 (catch)))
```

Each separately passed to actual bin/lykn compile exits101 and panics at new
emitter/forms.rs2698 (`range start index 2 out of range for slice of length1`).
The new catch-tail branch slices parts[2..] without validating a binder slot.
The checked route can already have recorded a normal statement-only diagnostic,
but the subsequent lowering panic bypasses its checked failure boundary.
Rust no-input-driven-panic guidance and the prompt's existing diagnostic
obligations require a narrow guard before that new slice. Do not merely replace
it with an empty body and let invalid syntax silently through.

The unchanged top-level `(try 1 (catch))` also exits101, at legacy codegen
emit.rs1125 (`range start index1 out of range for slice of length0`). Codegen
and runtime-name files are unchanged from baseline. This is a separate existing
malformed-catch residual; it does NOT establish that checked-tail preservation
is adequate or excuse unsafe newly added code. CDC initially considered the
shared panic class sufficient for deferral; root correctly required the scoped
new-adapter repair. No broad parser rewrite or #8 reopening follows.

## Disposition and next verification

TT-01 remains Operator-resolved. TT-02/TT-03 stay open. First FORMAL source
correction01/5 is issued as cc-prompt-iteration04.md; previous0/5 initial
self-check/transport history is retained. CC owns the repair after explicit
handoff; CDC will independently reproduce checked+unchecked normal diagnostic,
nonpanic/no-artifact behavior, valid empty-body control, focused suite and final
required gate on the new commit. Prior green evidence is historical applicability
context only; it is not silently upgraded across the repair.

## Correction01 independently resolved on ef8598bc — 2026-12-14

Read the four-line guard and CLI regression delta. Both formerly panicking
inputs now independently exit1: catch-binding error / original checked
statement-only error, no unwind. Own focused5/5 reproduces real output
noncreation/preservation and valid empty-body controls. Own make check exit0:
55 Rust result groups, JS/Lykn1737 tests80 steps, docs486, all passing. Actual
browser build0 and cargo package-list0/empty stderr reproduced; all3 embedded
modules present. CDC-01 resolved; legacy top-level residual remains separate.

## Blocking CDC-02 — last logical operand loses result-tail role

Actual source at ef8598bc (owned target logical-tail.lykn):

```lykn
(func logical-tail :returns :number :body (or false (try 42 (finally 99))))
(console:log (logical-tail))
```

Native compile exits0, but result initializer is `false || try { ... }`;
Deno2.9.6 exits1 with SyntaxError Expression expected. This is a valid last
operand result-tail composition, distinct from an earlier value-tested operand.
Existing direct-logical Return adapters provide needed control flow, but tail
admission/normal summaries omit it. Root confirms the repair is within scope.
Verdict stays changes requested; correction02/5 is cc-prompt-iteration05.md.
Earlier green evidence retains actual source pins, not automatic acceptance of
the repair. A compact existing-adapter/admission/NoValue census follows the
bounded logical fix before final gates, not an open-ended investigation.
