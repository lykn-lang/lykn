# Arc09 S01 surface example census

Source pin: `edc81976ab4aea0453c9ddb284e4af49d18dee0e` on `codex/p03-binding-discoverability`.
Inventory command: `git ls-files 'examples/surface/*.lykn'` (27 tracked `.lykn` files).
No files outside the two assigned examples were edited.

| File | Disposition |
| --- | --- |
| `account-transitions.lykn` | **Changed, lines 37–38:** group interest rate and denominator; both remain module-scoped because `make-account`'s `apply-interest` closure uses both at lines 47–53. |
| `browser-app.lykn` | Keep the existing scoped `let` for the element and related display values; no additional surrounding-scope declarations to group. |
| `browser-quotes.lykn` | Keep `quotes` and `el` separate at module scope: data and selected DOM element serve independent roles. |
| `church-numerals.lykn` | No related adjacent binding group; the lesson is about function encodings and conversions. |
| `closure-objects.lykn` | Preserve existing local grouped `let` scopes in constructor/closure examples; no surrounding-scope widening. |
| `collection-folds.lykn` | Preserve local `let` for the min/max calculation and single `digits` binding for formatting. |
| `contracts.lykn` | Keep distinct constants and cells separate; they demonstrate separate contract and mutation cases. |
| `data-types.lykn` | Keep `my-tree` and `config` separate; independent examples for ADTs and object data. |
| `factorial-cli.lykn` | Keep local `factors` computation and CLI argument `let`; they have different lifetimes and roles. |
| `fetch-sequential-and-concurrent.lykn` | Retain as controls: single `bodies` cell at line 31 and scoped result `let` at lines 48–54. Before/after control run prints `{"sequential":["first","second","café"],"concurrent":["first","second","café"]}`. |
| `fish-messages.lykn` | **Changed, lines 73–82:** group the three awaited request results within `try`; sequential initializer order is preserved. Registration remains before the group and both port closes remain in `finally` (lines 71 and 92–94). |
| `fizzbuzz.lykn` | Keep one derived `numbers` binding; no related neighboring names needing the surrounding scope. |
| `geometry-and-units.lykn` | Preserve existing local grouped `let` for related conversion results; it does not need wider scope. |
| `goal-planning.lykn` | Preserve nested scoped `let` groups for each recursive planning result; scopes correspond to the local computation. |
| `grouped-mutation.lykn` | Keep the link object and two cells separate; they are distinct targets from the grouped mutation lesson. |
| `guessing-game.lykn` | Keep the mutable transcript cell and per-iteration status binding separate; state lifetime differs. |
| `handler-replacement.lykn` | Preserve dispatcher closure state and local result `let`; existing scopes reflect mutation and result lifetimes. |
| `i18n-notifications.lykn` | Keep separate greeting/template examples; independent values and use sites. |
| `in-memory-record-queries.lykn` | Preserve existing local `let` for query projection/result values; no broader scope needed. |
| `main.lykn` | Keep greeting and taglines separate: independent module values with separate demonstrations and use paths. |
| `message-channel.lykn` | Retain as effect-order control. Listener/promise setup and sends are interleaved at lines 34–51; the request/reply pair is already local `let` at lines 52–56. Run prints `{"oneWay":"hello","request":"ping","reply":"pong"}`. |
| `message-counter.lykn` | Retain as additional effect-order control: install listener promise, send, then await, repeated twice at lines 59–68. These operations must remain interleaved. |
| `message-ring.lykn` | Preserve local grouped `let` for channel/port setup; result binding remains within the existing effect sequence. |
| `recursive-functions.lykn` | No candidate related adjacent binding group; function definitions are the lesson. |
| `short-circuit-macro.lykn` | Keep the event cell distinct from its recording function; unrelated roles. |
| `showcase.lykn` | Keep the cell, threading result, and object fixture as separate demonstrations. |
| `threading.lykn` | Conditional candidate at lines 44–57 (paired fixtures and lookups); not selected because the pre-change run fails: generated JS raises `ReferenceError: str is not defined` at `str.slice(...)`. The plan requires proving the original lesson before selecting this candidate; leave unchanged. |

## S01 observations

Baseline and changed `account-transitions.lykn` both exit 0 and print:
`{"original":10000,"withInterest":10600,"afterDeposit":13100,"afterWithdrawal":10100,"rejected":true,"balanceAfterRejection":10100}`.

Baseline and changed `fish-messages.lykn` both exit 0 and print:
`{"before":0,"child":"carp-2","after":1,"id":"carp-1","species":"Carp"}`.
The requests still await count, reproduce, then info in order; the `finally` still closes both ports.

`lykn fmt` default output differs only at each intended grouped binding. The default `lykn fmt --check` passes on both baseline and changed files. At `--line-width 60`, formatter output likewise differs only at those grouped binding forms; `lykn fmt --check --line-width 60` fails on both baseline and changed files (pre-existing layout mismatch). No independent example or formatter golden was rewritten.
