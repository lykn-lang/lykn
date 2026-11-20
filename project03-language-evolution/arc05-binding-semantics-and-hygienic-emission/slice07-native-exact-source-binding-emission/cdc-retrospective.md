# S07 CDC retrospective

Root coordination and design review, 2026-11-20. S07 delivers exact
native Source binding identity in the complete-unit emitter. The
opening source was `a170be58`; the candidate for independent close
is `698a6ecea1319e94df70a8cf22434384bf113992`. This record reads the
issued assignments, held source/runtime reproductions, archived gates
and final handoffs. Sol's [verification](cdc-verification.md) governs
acceptance. The data points below describe this slice and its fixtures.

## What made the work difficult

The planner and the writer interpret the same tree. Raw node spelling
alone does not reveal how the consumer uses its children. A legacy
catch binder is emitted through the expression writer. A nested
`default` or `rest` can switch one child to ordinary pattern grammar.
The same-position `spread` keeps the legacy role. Missing that
distinction changes which nodes introduce definitions, which children
are executable, and whether a shorthand rename needs an expression
pair or an alias pattern.

I initially gave the wrong operand rule for one-operand `if`. The
[first independent refinement](artifacts/cdc/core-refinement01.md)
showed that its condition is executable in the actual writer. Later
assignments likewise needed writer cardinality, grouping and source
occurrence controls. The independent holds found real errors that the
then-green focused suites could not see. [Activation](artifacts/cdc/activation.md),
[correction03](artifacts/cdc/correction03.md) and
[correction04](artifacts/cdc/correction04.md) retain the reproducers.

The fifth pass cleared the full product gate. The independent
`spread` replay still printed `8 8`, with `100 8` required. The
baseline compiler admitted the same source and emitted identical
bytes. This was an inherited capture that persisted in the new planner.
Root's pre-correction check showed a wrong default value and an
unbound renamed shorthand in the same branch. The three `rest` controls
passed. These exact pairs located the defect in two planner traversals
and their effect on the rewrite mode. [Held pin and before cases](artifacts/cdc/correction05.md)

## What helped

The explicit operand check separated that defect from the larger
corrected scope. The operator authorized one extra pass. Luna changed
the two planner branches and added one CLI regression group. Sol
then used the archived source bytes with the committed candidate.
The first focused aggregate tripped a stale release-binary guard.
Rebuilding the local release artifact restored the existing CLI check
with the source unchanged. [Implementation and focused receipts](closing-report.md)

For the public follow-through, CDC should carry writer grammar and
consumed slot information together when reviewing the planner. A pair
such as the legacy `spread` and ordinary `rest` forms should force
distinct local and foreign names at the actual runtime consumer. Test
the definition, executable default and stable shorthand key at each
grammar transition. An aggregate gate remains useful for preserved
consumers and delivery. The fifth-pass result shows why its population
alone cannot establish a grammar boundary that it never exercises.

## Downstream routing

The accepted native scope supplies Arc05 BS-07 and the native input
for S08 and composition. Arc04's original LC and QA rows retain their
existing owners and completion gates. Arc06 LI-04 receives the exact
`a170be58..698a6ece` range for the native Source, CLI, generated JS,
kernel JSON, protected interop, diagnostics and guide impacts. The
existing public Source, qualified ADT, integration and Project07
research, book and human-review work retain their existing scope.
