# Correction 02 · carry an immediate result into a throwing callback

At [C2](slice-plan.md) preview 4, 298 of 300 observations agreed.
The two remaining failures involved a typed bind inside a `do` under
`try`. Public and browser refused `map-result` because B was missing
even though the binding specified both output slots. The only callback
exit throws. It contributes no result and must keep the expected B
intact. The exception must propagate to the existing catch.

Luna Public CC works in an isolated copy of `64fabc98` during gate 1.
Reproduce the reviewer fixture, fix expected-type routing and include
negative controls for a genuinely missing slot and incompatible
handler. Preserve lexical scope, selected evaluation and existing
ordinary and branch checks. The coordinator integrates into the
dedicated C2 branch only after the full run on its parent stops.
Sol CDC independently repeats the consumer matrix on the corrected
products. The paired Book stays at `b89c3c2`. Use [the original
tooling rules](cc-prompt.md), including Lykn only for verification
helpers and no Python or substitute scripts.

## Additional findings before integration

Keep the same model pair. The first full gate stopped on two native
CLI tests. The separate remaining suite exposed a third instance of
the uncontextualized function problem and two Public regressions.
Native CC restores ordinary untyped functions, including shadowed
`genfunc`, `type` and a destructured function in the tail-try corpus.
Public CC restores the existing construction limits and the two
monomorphic match-subject paths. Run the unchanged earlier tests.
The independent callback guard mutation witness must also fail closed
for if and cond. Treat a checked number as excluding NaN. In callback
proof only, allow a numeric left operand plus or minus a finite literal.
Avoid wider arithmetic proof without separate evidence. Both paths
must preserve specific diagnostics for conflicting callback choices.
Keep all these findings together under the same correction.
