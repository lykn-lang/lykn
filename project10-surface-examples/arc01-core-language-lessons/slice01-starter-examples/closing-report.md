# Starter examples implementation return

CC source candidate `1045d122f993a55381782590b200074ce72519f1` on
`codex/project10-surface-examples`, based on
`641618012a3fe7b9f3d097431be9963ff621d2e6`. This records the GPT-6 Luna/high
implementer's return for [the issued assignment](cc-prompt.md). The candidate
adds three source files. The initial return preceded the Operator layout decision.

| Row | Implementer return |
| --- | --- |
| ST-01 | Proposed done. The three files retain the four pinned LFE origins, original authors and Apache-2.0 notice. Changes are contained in the three source files. |
| ST-02 | Proposed done. The real pinned Lykn CLI and Deno 2.9.6 passed check, lint and all documented runtime and invalid-input controls. |
| ST-03 | Formatter evidence produced. Every stdout preview differed and all source hashes matched before and after. Operator layout review is pending. |
| ST-04 | Committed the exact candidate and ran both working and cached diff checks. CDC ran the combined gate and the independent reviewer reran the focused checks. See [verification](cdc-verification.md). |

The direct `lykn check` and `lykn lint` invocations used all three source paths.
`lykn run examples/surface/fizzbuzz.lykn` printed
`[1,2,"Buzz",4,"Fizz","Buzz",7,8,"Buzz","Fizz",11,"Buzz",13,14,"FizzBuzz"]`.
`lykn run examples/surface/church-numerals.lykn` printed `[0,3,5,25]`.
The factorial CLI with `0`, `12`, `25` and `100` printed exact results and
exited zero. No argument, `2 3`, `-1`, `1.5`, `12x`, `101` and a
space-prefixed `' 12'` each exited 2, produced zero stdout bytes and showed
one stderr usage line. All use the actual CLI and Deno.

## Bubble-up to Arc 01

The three checked examples deliver the starter source candidate. The
[layout comparison](artifacts/layout-review.md) is the durable review
artifact and keeps the prospective goldens identifiable. The current
compiler's type guard rejects native BigInt under `:bigint`. The example uses
`:any` at that boundary and documents exact arithmetic. CC also encountered
an unused-binding lint finding for a colon-method receiver and used a direct
`Array:from` mapping in the Church demo. Both observations apply to later
authoring on this pin. The port succeeded using current surface forms and
host APIs. Arc 01 remains active at the layout gate.

## Final implementation return

The Operator approved the layouts on 2026-12-13. CC executed
[iteration 01](cc-prompt-iteration01.md) and committed the usage call wrap at
`256a11fa993d11cf66654225fadef647913f4241`. The only diff from the previous
candidate is whitespace in the factorial usage body. CC compared the two
compiled JavaScript outputs byte for byte. Check, lint, factorial 12 and the
no-argument rejection all reproduced at the final pin.

| Row | Final disposition |
| --- | --- |
| ST-01 | Done. The three sources and four pinned origins remain in scope. |
| ST-02 | Done. The prior runtime matrix applies, with factorial compilation and affected runtime paths rechecked. |
| ST-03 | Done. The Operator accepted the layouts, and the exact approved sources are frozen in the [layout record](artifacts/layout-review.md#approved-golden-source). |
| ST-04 | Done. The narrow local commit passed independent verification and the full gate. |

The [verification record](cdc-verification.md#approved-wrap-and-final-verification)
has the final receipts. This closes the initial Arc 01 slice locally and
supplies the three source examples for #10. The formatter implementation,
width policy and source integration remain separate work. The only durable
supporting artifact is [the layout record](artifacts/layout-review.md).
[CDC retrospective](cdc-retrospective.md)
