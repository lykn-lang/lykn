---
project: project08-maintenance
slice: slice03-exported-adt-pattern-bindings
status: closed
planned-release: null
depends-on: []
---

# Exported local ADT pattern bindings

Primary owner of [GitHub #9](https://github.com/lykn-lang/lykn/issues/9).
Locally verified in Autonomous Mode under the [programme contract](../project-plan.md).

## Useful result and dependencies

Exporting a type in the same module must not change constructor-field matching.
The report's `(export (type T (E :string a :number b)))` plus a match returning
`(+ b 1)` must bind the same fields and return `42` for `(E "x" 41)` as its
unexported counterpart. Today's issue comment reproduces the ReferenceError on
2d0470ea. This is prior reported evidence, not a fresh run in this planning task.

[P03 Arc04/S02](../../project03-language-evolution/arc04-qualified-adts/slice02-existing-adt-correctness/slice-plan.md)
accepted nested/zero-field repairs only. Its acceptance stays intact. Coordinate
with [Arc04 owner/case work](../../project03-language-evolution/arc04-qualified-adts/arc-plan.md)
and [Arc06 module interfaces](../../project03-language-evolution/arc06-adt-modules-and-library-integration/arc-plan.md),
but do not make this same-module fix wait for qualified/nominal or imported ADTs.

## Scope and verification

Inspect actual export unwrapping/type metadata collection and pattern consumers
at the current source pin before choosing a repair. Require the original paired
exported/unexported runtime witness in native and public compilers, plus actual
packaged/materialized public delivery where its files change. Exercise typed
field selection, renamed pattern locals, nested/zero-field cases, guard fallback,
field read order/once-only behavior, and consecutive compilation isolation.
Assert correct values and no undeclared bindings; text shape alone is insufficient.
Preserve supported export spellings, string-tag compatibility and public API.
Add a representative guide example or an evidence-backed no-op disposition.

Out: importing ADT metadata across modules, new qualification/branding/ABI,
fixing unrelated pattern semantics, or claiming broader Arc04 acceptance.
If current source already fixes the report, prove it with the paired regression
and independent delivery check rather than authoring an unnecessary change.

## Re-entry and exit

The intake assigned CDC to refresh source and coordinate Arc04 overlap.
Retain supporting observations under `artifacts/` when needed.
Exit requires all [EA rows](ledger.md), independent verification at the final
candidate, explicit integration state, and a bubble-up to Arc04/Arc06 and P07
authoring consumers. No source propagation or issue closure is implied.

## Parallel handoff for Project 09

**First executable result.** At the refreshed accepted baseline, run the
exact exported and unexported local type pair on the native and public
paths. Both should return 42 after repair, with matching field values and
order. Preserve the failure if it reproduces. Compare the before/after
runtime result and complete the existing EA ledger.

**Likely ownership.** Native and public declaration collection,
type metadata and pattern binding, with paired compiler regressions.
Inspect export wrappers and the shared metadata population path before
changing match lowering. Prefer supplying the same local constructor
metadata to the existing match implementation under either export status.
The local repair can proceed independently of source imports and formatter
changes. Check overlap with Project 03's active compiler or delivered
payload work before writing shared files.

**Project 09 handoff.** Report the accepted compiler routes and exact
commit if the port chooses exported, locally matched ADTs. Keep the
same-module fix distinct from imported ADT interfaces. Suggested task
branch `codex/lykn-9-exported-adt-bindings`.

## Assignment and baseline, 2026-12-13

The Operator selected GPT-6.1 Sol/high coordination and separate GPT-6
Luna/high implementation and independent review, with collaboration-framework
3.2.0. The endpoint is this issue's locally verified slice. The managed
Lykn task worktree uses `codex/lykn-9-exported-adt-bindings` at exact
GitHub `release/0.6.x` base `9e67f9800a15e6747977ea5ba83a0ae389d8a4cf`.
The canonical planning worktree owns this plan. The independent reviewer
records the exact-candidate verdict in `cdc-verification.md`.

CDC directly reproduced the old native failure at `64161801` and verified
that both spellings return 42 in the native CLI and the public ESM on the
current release. Native analysis collects direct type declarations through
`SurfaceForm::Export` at the current pin. `ead939c3` introduced direct
exported ADT registration, and `b44b52ef` now supplies unit-local type
ownership. The current native tests cover zero-field inline exports, and
the cross-compiler suites cover recursive unexported patterns. The
paired typed-field case in the issue lacks a dedicated regression.

The [current assignment](cc-prompt.md) adds that regression with the
existing test drivers and verifies delivery. The compiler, payload and
public API designs stay outside the test-only scope. Release integration,
GitHub closure and publication require separate authority.

## Verified local close

The regression candidate is
`1a1cb0520ea81b7576bc9bd1604023aba33d951a` on
`codex/lykn-9-exported-adt-bindings`. Exact-source independent review,
the full gate, and the delivered compiler replay passed.
[Closing report](closing-report.md), [verification](cdc-verification.md),
and [retrospective](cdc-retrospective.md) record the EA decisions.
The same-module native and public behavior already works on the pinned
release. The new test coverage awaits release integration.

## Version history

- 2026-12-13 v1.0: Own #9 as a bounded correctness regression, not new ADT semantics.
- 2026-12-13 v1.1: Prepared the isolated parallel handoff for Project 09.
- 2026-12-13 v1.2: Opened #9 with a reproduced historical failure and a test-only regression assignment against the current working compiler.
- 2026-12-13 v1.3: Closed the locally verified regression and recorded the same-module result for Arc04, Arc06, P07, and Project 09.

## Release integration, 2026-12-13

The Operator approved release integration, CI verification, issue closure
and scoped publication. The regression is on GitHub `release/0.6.x`
as `0ad98903`. The integrated `make check` and all six hosted CI jobs
passed. GitHub issue #9 is closed as completed.
[Release and CI receipt](artifacts/reproduction-and-verification.md#release-integration-and-ci-2026-12-13)
