---
project: project08-maintenance
slice: slice02-expression-diagnostic-disposition
status: planned
planned-release: null
depends-on: []
---

# Expression diagnostic phase disposition

Owner of [GitHub #3](https://github.com/lykn-lang/lykn/issues/3). Planned, no CC
assignment. Apply the [programme delivery contract](../project-plan.md).

## Useful result and preserved evidence

Resolve the remaining architectural request, not the already-fixed emitted
runtime throw. [P02 Arc10/S04](../../project02-language-toolchain-alignment/arc10-compiler-completion/slice04-no-else-if-expression-error/slice-plan.md)
closed early rejection; [P03 checked emission](../../project03-language-evolution/arc01-compiler-semantic-integrity/slice02-checked-emission-results/slice-plan.md)
subsequently changed error transport. The issue's 2026-12-13 retest at 2d0470ea
reports immediate compile/check rejection and no output, while retaining the
analysis-phase request. Keep these distinct from current-phase observations.

## Decision, delivery and verification

Before implementation, CDC reads the current native/public paths and supplies
an Operator-reviewed phase contract: a pre-emission diagnostic as requested,
or an explicitly accepted current-phase disposition with rationale. A proposal
to keep checked emission is not permission to close an analysis-pass request.
Specify source location/message/error-channel behavior and how public compiler
exceptions represent compiler diagnostics rather than generated runtime throws.

If migration is selected, deliver it end to end in this bounded slice with tests
and docs. Preserve first-fatal behavior, no successful partial/invalid artifacts,
all supported compile-with/without-output paths and the documented check subset.
Both native and public entry points must reject value-position no-else if before
running generated output. Positive controls: statement-position no-else if,
two-branch expressions, nested function/class/try/switch contexts. Raw/kernel
and browser/materialized routes must be explicitly classified, not assumed equal.

Out: redesigning DD-50 semantics, broad JS analysis parity, unrelated diagnostic
polish, CI repairs, or closing the historical slice again.

## Re-entry and exit

Select this slice for a source-grounded phase disposition; any investigation
beyond routine assignment design needs its own agreement. Issue an executable
prompt only after the phase decision and actual source readiness. Supporting
evidence belongs in `artifacts/` if needed. Exit requires all [ED rows](ledger.md),
independent review, and the explicit architectural disposition plus regression
proof or justified accepted no-op. Ticket closure remains separately authorized.

## Version history

- 2026-12-13 v1.0: Assigned #3's residual phase contract without undoing accepted fixes.
