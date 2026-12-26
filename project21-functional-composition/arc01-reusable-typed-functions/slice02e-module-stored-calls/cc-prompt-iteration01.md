# S02e supplement — ordered module and effect witnesses

This supplements [the initial assignment](cc-prompt.md) without changing its
binding scope or implementation design. Preserve the initial prompt unchanged.
Source/write ownership, all four acceptance rows, tooling policy, frozen-window
handoff and all exclusions remain binding. **No Python execution is permitted;
all newly authored tooling remains Surface Lykn; no Ruby, Fennel, handwritten
JavaScript/Node or shell scripting substitutes.** Existing product source and
tests retain their assigned languages.

The lead added fifteen source witnesses under task
`target/p21-lead/s02e/ordered-before/inputs`, with actual four-route baseline
in `target/p21-lead/s02e/ordered-before.log`. Read the complete fifteen inputs
and log before dependent edits/tests; record query extents separately from text
reads in `artifacts/cc-execution.md`. These witness the initial prompt's existing
MC-03 ordering/local-scope/effect requirements. Lead owns their independent
replay; reuse relevant shapes for your focused proof.

Required dispositions:

| Witness | Contract |
| --- | --- |
| `do-use` | Valid sequential module `do` local scalar proof executes 42. |
| `do-alias`, `do-later` | Diagnose invalid alias/input uses inside module `do`, with actual call-site type diagnostic. |
| `earlier-bad`, `after`, `group-bad` | Reject already-established exact slot's invalid input. |
| `later-value` | Do not invent the later x's type at the earlier use; native must diagnose unproved input as the existing JS routes do. |
| `before` | Retain existing ordered-module policy: no earlier exact slot fact before its later declaration, output remains 42. Do not seed end facts to force a rejection. |
| `group-good` | Native currently prints 42; Public/browser currently reject because earlier grouped scalar proof is absent. Keep the JS baseline explicitly separate; do not broaden grouped proof to repair it in this slice. |
| `noop-shadow` | Local string callable executes `tea`, then restored outer number slot prints 42. |
| `earlier-value` | Incoming earlier scalar fact supports valid skipped call and final 42. |
| `skip-mutation` | Output `42 0`, skipped branch does not mutate. |
| `live-mutation` | Output `2 1`, selected increment happens once. |
| `dynamic-yes`, `dynamic-no` | Outputs `42 7` and `2 8`; runtime branch value/effect selection stays intact. |

Do not alter the binding expectation to match a replay implementation. If a
required native change unexpectedly forces a new policy for these witnesses,
return the concrete source/output and hold that affected work.

This is an additional evidence packet, **not a substantive correction**: no
candidate has been submitted or rejected. Substantive correction count remains
zero. Preserve later genuine correction prompts and counts independently.
