# L3.1 corrective iteration 02

This follows [cc-prompt.md](cc-prompt.md). The integrated replay passed
195 focused oracles over 315 route observations. Independent review
then reproduced unsound arithmetic evidence in both implementations
and an ordinary primitive-call regression in native. Public also
regressed an existing invalidation control. The paired Book sources
stay fixed in this iteration. Return to CDC review before acceptance.

Re-read the [slice plan](slice-plan.md), initial prompt, ledger and the
affected sections of the current Rust or Public checker.

## Arithmetic stays at the primitive return boundary

A fresh `(Option:Some (/ 0 0))` cannot establish `(:Option :number)`.
Both compilers accepted that construction. Actual checked output later
rejected the selected payload as `NaN`. Do not infer a concrete producer,
field or consumer type from arbitrary arithmetic. A normal arm with an
unresolved result cannot borrow another arm's type. Preserve the original
complete explicit return and implicit tail `(* grams 2)` using the existing
primitive return assertion boundary. Continue diagnosing known wrong
payload uses and loss of current field evidence. Replay the original
14-output examples and both profiles' actual writable controls. Keep
applied-return composition and call-result inference behind existing gates.

## Public invalidation

In test/forms/parametric-type-construction.test.js, a typed alias after
Object.assign replaces an ordinary field must fail again. The same value
must fail as an actual argument to a direct local applied formal. Sparse
arrays skip holes in Array.every and Array.some. Represent unresolved
arguments explicitly and prevent such facts from comparing as complete
instances. Keep owner evidence separate. Confirm with the old test and
a fresh actual compiler regression. Frozen stability applies to the
selected outer owner and its own scalar slots.

## Native scoped primitive calls and lint

Keep ordinary primitive calls on the existing runtime assertion path.
In a file with no ADT, a typed `echo` called with a string retains its
prior compile/checked-runtime behavior. Restrict the new primitive
consumer check to proved selected-arm values. Preserve static rejection
of a wrong payload at a direct primitive consumer.

Address the four Clippy failures in the task scratch
`integrated-make-check.log`: filter with map, both question-mark
conversions and a let-chain. Keep the full lint gate.

Use actual compilers and runtimes. No Python or fakes. Own the same
lane as in iteration 01, with root responsible for integration and the
generated expander copy. Record exact commands, inputs and outcomes.
Promotion and cap changes remain outside the corrective work.
