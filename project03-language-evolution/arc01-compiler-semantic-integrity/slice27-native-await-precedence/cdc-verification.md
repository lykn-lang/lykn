# Independent CDC verification

Sol 6.1 High accepted S27 at
`be18fd3427eb476ef2dc6e8fcb2fd93e3353c8cc`, tree
`c3d547aafc7a23353cb1738ec787a71382dd5823`. The parent
`16b2ff53f7bb21c3d9dd1aae8e786387df022c19` is the green
published S14 release.

The review began with prospective independent Source and value
oracles on the published baseline. The task compiler and canonical
gate ran after Luna returned the build lease. The exact task pin
and clean tracked status were confirmed at completion.

| Row | Independent disposition |
| --- | --- |
| AP-01 | Reproduced lazy operands and rejection identity, assignments/compound assignment, arrows, yield/delegation and ordinary await call shape. |
| AP-02 | Reproduced awaited member access, receiver-preserving calls, constructor and exponentiation values and native grouping. |
| AP-03 | Canonical gate, six embedded populations, 20 byte comparisons, cold transport, DD-37 and prior async/S14 replays passed. |

All 22 Sources passed seven actual compiler routes (154 module
evaluations), including four independently authored witnesses,
six frozen root reproductions, six permanent new fixtures,
five prior async-value fixtures and the original S14 witness.
Every final value oracle, execution status and stderr expectation
matched. Cold transport executed 108 modules and a strict negative.

The independent review retains the first invalid bound-head
let probe and the separately valid let-await reproduction.
It corrects only the independent witness's expression shape,
with the same prospective oracle. The separate public defect
is recorded in the backlog. See the [closing report](closing-report.md)
for the complete packet and its integrity receipt.
