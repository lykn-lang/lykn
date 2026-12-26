# S02e correction-1 supplement — preserve normal exact argument proof

This supplies source-grounded witnesses for [iteration02](cc-prompt-iteration02.md)
while that correction is in progress. It is not a second substantive correction:
the count remains **1**. Preserve all earlier prompts and results. All initial
scope/write/freeze/gate rules remain binding. **No Python execution is permitted;
all newly authored tooling is Surface Lykn, with no Ruby, Fennel, handwritten
JavaScript/Node or shell scripting substitute.** Product Rust/JS/test edits
retain their assigned homes and languages.

The in-progress JS `checkStoredUses` hand-rolls call arity and argument fact
inference. That can discard normal proof of `(step (id 40))`, a conditional
argument, a scoped-let argument or another exact call's result. Resolve actual
exact identity first, then reuse the existing invocation/inference path under
properly isolated state. Do not invent another callable algorithm or broaden
arithmetic proof. Suppressing unrelated generic enrollment must not suppress
the existing normal inference of an actual exact call's arguments.

Required-data before dependent repair/tests: complete paired inputs and baseline
rows at task `target/p21-lead/s02e/shapes-before/inputs` and `shapes-before.log`.
There are fourteen sources, four compile routes per source, and fourteen unique
native checks. Record actual coverage in `artifacts/cc-execution.md`.

| Paired labels | Required result |
| --- | --- |
| `identity`, `choice`, `call`, `let`, `shadow` × true/false | All routes preserve successful execution with output 42. The shadow's fn parameter is broad `:function step`; it must not inherit the outer exact slot. |
| `math` × true/false | Reject with the normal missing checked/proved type evidence for the exact step argument. Selected math already rejects on baseline; the skipped case must not fabricate proof or escape its obligation. |
| `shadow-bad` × true/false | Reject with the existing contextual generic type conflict for id (`:number` result context versus `:string` argument), on skipped and selected paths. |

The baseline accepts skipped math/shadow-bad because these are exactly the
missing-use defect; their selected counterparts establish the proper diagnosis.
Keep all existing 320-route and twelve admission preservation populations and
their distinct limitations. Lead owns independent replay of these added
witnesses. Use representative shapes in durable native/JS product tests.

Native host/non-host literal branches currently duplicate much of the snapshot/
ordering logic. A shared ordered branch path is recommended if it preserves
the exact iteration02 diagnostic and selected/outgoing-state oracles; do not
make stylistic simplification a reason to change them. Stop on a substantive
policy discrepancy and return its actual input/output rather than weakening
the checks.
