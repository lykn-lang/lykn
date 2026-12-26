# S02 retrospective

[Assignment](slice-plan.md) · [Acceptance](ledger.md)

## What the first example hid

A top-level callback beside a generic definition can work even when
the ordinary module never enters the same checker. Run the same small
program alone, beside an unrelated declaration and inside a function.
Then change only the argument or only the promised result. Applying this
sequence exposed both the enrollment gap and the local slot gap. Reuse
it for a returned closure.

A rejected program with two type transitions makes a poor test for the
second transition. In the LS-05 broad-function round trip all routes
rejected. Removing the last narrowing in LS-06 showed that native already
rejected the first assignment. Keep the intermediate program as a
positive control. D-2612-EXBR records the difference separately.

## What survived integration

* Preserve the actual emitted program as well as source, diagnostic,
  exit and output. An old CLI and a newly staged compiler can agree by
  accident. [S02c](../slice02c-compiler-freshness/closing-report.md)
  made same-version cache identity and embedded payload parity testable.
* Share local fact installation only after identifying the information
  each binding form is allowed to carry. A destructuring pattern shadows
  names without assigning a scalar initializer's facts to every leaf.
* Distinguish a measured saving from a change to a budget. The first
  consolidation fit the original limit. The later checkpoint needed
  Duncan's [explicit policy change](../artifacts/ls04-amended.md).
  Review the temporary limit at Arc01 close or before any increase.
* Check teaching examples two ways. The previous evaluated array was a
  useful regression assertion but a reader running the file saw nothing.
  The lesson now prints the result and still evaluates to the array.

## Checking a skipped branch

A branch can supply no runtime effects and still contain a call whose
arguments must be checked. Check in a copy of the incoming environment.
The distinction also applies to names. Hiding an outer binding prevents
a false proof, but the pattern itself may supply a valid inner type.
Always pair the wrong-type test with a valid use of that same name.
The [match review](../artifacts/s02e-review.md) turned a passing build
into an actionable hold by testing guards, arms and sibling scopes.

## Next design question

What evidence can a function return across a call boundary? Start from
the [finite offset](../artifacts/offsets-and-scope.md) and keep an
unconstrained numeric offset as a counterexample. Carry forward the
original broad factory as a separate control. Neither a callability
guard nor a successful invocation on 40 proves an exact returned
signature. RF-03 owns that question.
