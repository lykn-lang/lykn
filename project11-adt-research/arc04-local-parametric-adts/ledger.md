# Arc04 local parametric ADTs ledger

## Final acceptance · December 22, 2026

The [independent verdict](artifacts/acceptance/independent/README.md)
supersedes the historical statuses below for `7afe1df8` and Book
`9c769baf` only. The original release still has D-2612-UGEN.

| ID | Private decision | Evidence |
| --- | --- | --- |
| PA-01 | Accepted | [Declaration and dormant-owner controls](artifacts/acceptance/correction-01/report.md) |
| PA-02 | Accepted | [Actual constructor routes](artifacts/acceptance/candidate.md) |
| PA-03 | Accepted | [Substitution, nested paths and guards](cdc-verification.md) |
| PA-04 | Accepted | [Clean combined gate and paired teaching](artifacts/acceptance/candidate.md) |
| PA-05 | Accepted | [PT-06](artifacts/acceptance/cc/report.md) and [comparison](artifacts/acceptance/candidate.md) |
| PA-06 | Accepted | [Mutation, escape, reconstruction and primitive limits](artifacts/acceptance/independent/README.md) |
| PA-07 | Accepted | [Identity, ABI, strict TS, output and budget](artifacts/acceptance/candidate.md) |

## Historical entry state and original criteria

2026-12-21. [PA-01 and local PA-02/05 promoted](../../project03-language-evolution/arc13-local-parametric-construction/artifacts/promotion-receipt.md)
on compiler `c11e41bf` with Book `60da4c0`. Use this pair as the base
for the remaining local matching and composition checks.

2026-12-21. [L2 construction](../../project03-language-evolution/arc13-local-parametric-construction/closing-report.md)
verifies PA-02/05 privately, including expected-instance context and
the 24-case matrix. Applied matching and release acceptance remain open.

2026-12-21. [Independent L1 assessment](../../project03-language-evolution/arc12-lexical-type-parameters/cdc-verification.md)
accepts lexical declarations privately. Keep broader diagnostic guidance
and the [L2 entry checks](../../project03-language-evolution/arc12-lexical-type-parameters/closing-report.md)
visible. No generic value or release claim.

2026-12-21. [L1 declaration checks](../../project03-language-evolution/arc12-lexical-type-parameters/slice01-declaration-resolution/ledger.md)
receive PA-01. No construction or consumer acceptance follows from this gate.

2026-12-20. [L0a private evidence](../../project03-language-evolution/arc11-annotation-and-function-head-diagnostics/slice01-list-return-diagnostics/closing-report.md)
establishes the unsupported-list baseline for PA-01/03/04. When adding
type applications, retain malformed lists and named-owner controls.
These rows remain open until real type applications work.

2026-12-20. [L0–L3 and F1](../../project03-language-evolution/artifacts/parametric-delivery.md)
receive PA-01–07. [IM-05](../arc03-parametric-type-contract/slice03a-immutable-adt-defaults/artifacts/representation-decision.md)
requires frozen outer cases under a versioned producer contract.
Retain the writable controls and invariance. Earlier notes follow.

2026-12-20. PA-03/06/07 consume the [accepted inference rules](../arc03-parametric-type-contract/slice03-callable-relationships-and-gradual-boundaries/artifacts/callable-decision.md)
and [S03a controls](../arc03-parametric-type-contract/slice03a-immutable-adt-defaults/artifacts/controls.md).
Keep real mutable and nested writers even if a future producer protects
its own slots. A frozen getter can still change its answer. Verify
reconstruction against the original evaluated owner. No change of default
or variance is approved by this note.

2026-12-20. D-2612-RLST is a PA-01/03/04 migration control.
Replay [list and named returns](../arc03-parametric-type-contract/slice02-type-constructors-and-parameters/artifacts/release-controls.md)
with active and legacy owners, correct and wrong values, malformed
annotations and all compiler routes. Record the compatibility decision
before enforcement. Static rejection must survive assertion stripping.

2026-12-20. Private compiler `29fd099b` and Book `5d259dc4` are the
[S05 reference pair](../../project03-language-evolution/arc10-adt-subject-evidence/slice05-mutation-and-escape/closing-report.md).
For PA-03, carry the resolved arguments through a completed immutable
alias. For PA-05, vary one argument while keeping the family the same
in the two normal alternatives. For PA-06, use the changed payload,
stored alias, updater order and independent reconstruction examples.
Proving a tag still leaves every type argument to justify.

2026-12-19. PA-03 and PA-06 consume the relevant
[Arc10 proof and counterexamples](../../project03-language-evolution/arc10-adt-subject-evidence/ledger.md).
Record the accepted slice and revision for each fact used. The design
and any local proof leave separate generic delivery criteria open.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| PA-01 | Parameterized declarations resolve and diagnose consistently | Native/public actual declarations, parameter scopes, arity and compatibility controls | correctness-grade | Arc03 contract, DD-17 | verified privately for L1 | [Arc12](../../project03-language-evolution/arc12-lexical-type-parameters/ledger.md) |
| PA-02 | Instantiated ADT construction preserves selected type and owner | Actual constructive positive/negative payload tests and agreed nested, recursive and legacy controls | correctness-grade | Arc03 contract, Option/Result | verified privately for local construction | [L2](../../project03-language-evolution/arc13-local-parametric-construction/ledger.md) |
| PA-03 | Qualified patterns and typed boundaries use the substituted payload facts | Wrong-owner/shape, branch and admitted coverage controls across actual compiler routes | correctness-grade | Arc03 contract, Project11 exhaustiveness | open | — |
| PA-04 | Local parametric ADT delivery composes on the accepted compiler | Full applicable compiler/runtime checks, checked/stripped policy, emission/declaration/guide/Book evidence and independent row walk | correctness-grade | Arc03 contract, Project03 receiving scopes | open | — |
| PA-05 | Context and explicit arguments resolve partial constructors consistently | Replay PT-06 on both compilers and modes, including branch joins, conflicting arguments and corrected source. No silent dynamic substitution. | correctness-grade | PT-06, S02 | verified privately for L2 contexts | [L2](../../project03-language-evolution/arc13-local-parametric-construction/ledger.md) |
| PA-06 | Mutation cannot silently justify a narrower payload fact | Reject writable widening, mutate a real instance from JS, distinguish outer coverage from nested payload proof and replay validated reconstruction under both modes. | correctness-grade | PT-07, S03 | open | — |
| PA-07 | Static instantiation preserves the erased owner representation | Compare one versus several instantiations, factory/token/singleton identities and independent evaluations, strict TS controls, output size and browser budget. | correctness-grade | PT-07, S04 | open | — |
