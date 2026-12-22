# L3.3 iteration 04 · preserve the applied-return mutation diagnostic

Continue Autonomous Mode on the dedicated compiler branch at
`10133c21`. Luna 6 High CC owns the Public checker, its byte-identical
tracked embedded copy and focused callable tests if needed. Sol 6.1
High CDC independently verifies. Use [the slice plan](slice-plan.md),
[iteration 03](cc-prompt-iteration03.md), [work log](work-log.md), source
AGENTS, JavaScript/Deno and testing guidance and the Lykn skill and guides.

The first combined gate rejected the existing `mutate` example for
the wrong reason. The test expects “crosses a mutable operation”.
The new value-origin logic invalidates the parameter and a generic
return mismatch now masks that explanation. Preserve the more helpful
diagnostic without retaining stale evidence, weakening the test,
admitting new programs or losing concrete type and opaque-call errors.
Check the actual cause and keep the correction as narrow as possible.
Test both Public entries, a real mismatch, mutation and ordinary
success. Verify the existing focused construction and callable suites
from a fresh stage. Return exact changed paths and results before the
independent review and full gate.

Keep selected frozen macro admission, the separate native wrapper
finding and promotion out of this correction. No Python execution
is permitted. All authored research helpers, scripts, orchestration,
validation, evidence processing, JSON and command construction use
Lykn. No Ruby, Fennel, handwritten JavaScript/Node or shell substitutes.
Use shell only for direct invocations and simple filesystem lifecycle.
