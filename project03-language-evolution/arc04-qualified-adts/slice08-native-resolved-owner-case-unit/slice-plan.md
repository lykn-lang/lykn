---
project: project03-language-evolution
arc: arc04-qualified-adts
slice: slice08-native-resolved-owner-case-unit
status: active
version: "0.1"
---

# Native resolved owner and case unit

2026-12-13. The operator resumes the next roadmap slice in the established
Autonomous Mode with Luna 6 High CC and separate Sol 6.1 High CDC. The
binding prerequisite is [accepted and integrated](../../arc05-binding-semantics-and-hygienic-emission/closing-report.md).
Author in `.worktrees/contract-predicate-lowering` on
`codex/adt-native-owner-unit` from pushed `8a9a4e74db06e3e1ae5e2ceea7a469e53fa0f43a`,
tree `372ee31e3e8406759a8af6159ffd63968a791a5b`. The previously accepted task
branch remains available as `codex/qualified-adt-core` at `1081f5a7`.

## Outcome

Native source prepares one owned semantic unit for check, emission and DTS.
Within that unit, lexical queries must eventually distinguish owner and
case identities across equal short names, immutable aliases, shadowing, and
forward declarations. The [accepted contract](../slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md)
and [retired S03 owner design](../slice03-local-qualified-nominal-core/artifacts/b2b-owner-unit-preparation.md)
provide the authority. Reconcile historical source references against current
code. Qualified construction, patterns and nominal runtime activation are
Arc04 S11. Public analysis and later module/ABI work keep their assignments.

## First increment

The original B2-UNIT work already couples compile, dist and DTS with an
opaque `AnalyzedUnit`. In the current CLI, `check_strict` exits after
classification, and `cmd_check` reads the file twice. In native collection,
`Analyze::collect` registers a bare `SurfaceForm::Type`. The equivalent
inline `SurfaceForm::Export(Type)` reaches JS and DTS while its constructors
remain invisible to static matching.

On the released binary, bare incomplete matching gives `check` exit 0 and
`compile` exit 1 with a non-exhaustive diagnostic. Inline export changes
the compile diagnostic to unknown constructor. A mismatched typed literal
also passes `check` and fails `compile`. The frozen observations are in
[the baseline packet](artifacts/baseline.md). The first usable increment
joins the current pre-emission semantic path and corrects top-level
registration before typed occurrence work. The initial assignment is
[cc-prompt.md](cc-prompt.md).

## Subsequent S08 proof

- Collect typed local declaration and case identities with unit ownership,
  explicit normalized-key and collision facts, actual source occurrence
  binding, forward queries, alias capture and ordinary shadowing. Explain
  how legacy registry admission and new private facts coexist until
  activation, including macro-produced and export-wrapped declarations.
- Thread captured contexts through headers, grouped binding pairs and match
  clauses. Prove nested reconstruction sees the original scope. Preserve
  frozen source frontiers through analysis errors and subsequent units.
- Exercise check, JS, stripped kernel JSON and actual declarations with the
  same owner facts when those facts have real consumers. Preserve ordinary
  object-call and context-free raw kernel behavior. Do not infer completion
  of original LC-02/05 from the first increment.

## Version history

- 2026-12-13 v0.1. Open S08 from released BS-09 and stage the first
  pre-emission analysis increment. Retain typed resolution and nested
  reconstruction as open S08 obligations.
