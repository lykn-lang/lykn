# A throw before a dead let result

[The review witness](fixtures/retained-let-abrupt-tail.lykn) pairs a Reading result with a scoped let. Inside the let, a throw precedes a syntactically valid Other value. The latter can never become the result. Native `check` reports the omitted Reading sibling. The [first strict Public result](retained-let-abrupt-tail.json) says `ok: true`, which records the incorrect acceptance. [The original finding](failed-gate-let-abrupt.md) describes the stopped gate.

The compiler had three different ways to decide whether a form could finish normally. The effect analysis already knew to inspect the entire let body, while value analysis looked at its final expression. The repair shares the same check for explicit transfers in the supported forms. The initializer grammar is unchanged. Calls to user bindings that happen to share a form's spelling remain ordinary calls.

Use [the original comparison](abrupt-contract.json) followed by [six controlled variations](let-abrupt-controls.json). The [driver](verify-let-abrupt-controls.lykn) and [18 native checks](let-abrupt-native.json) vary the tail and whether control can reach it. A normal foreign or unknown alternative still prevents proof. An alternative with only an explicit throw contributes no value.

The [input builder](append-abrupt.lykn) takes the previous 613 programs, the original comparison, the six variations and a destination. The 620-program result has SHA-256 `91595b73426e2af9d47878d4ba4db9c6d69b1d96b16d3399ad31876cddb24dd5`. The [pre-repair replay](pre-abrupt.json) shows four misses, counting the reviewer's original source and its compact equivalent separately. The expanded comparison expects 280 accepts, 332 missing-case diagnostics and eight owner diagnostics.
