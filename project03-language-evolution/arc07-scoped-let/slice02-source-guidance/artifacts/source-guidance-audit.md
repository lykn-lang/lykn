# Repository binding audit

The source inventory uses release `fede5999` and the final
`codex/scoped-let-release` candidate. Project 10 at `7c61da5c`
already supplies all 17 added surface lessons. The source pass
searched tracked examples (70 files, including 43 directly under
surface/kernel), docs (65 files), README entry points and the repo
skill. Binding text, adjacent declarations, multiline groups,
document fences and browser script blocks guided review.
Historical examples and raw kernel declarations follow their
own intended syntax. Existing isolated binding demonstrations,
independent declarations, compiler and interop examples, and
values that genuinely feed multiple later consumers retain their
scope.

## Project 10 lesson dispositions

| Lesson | Disposition |
|---|---|
| `church-numerals.lykn` | Retained: no related ephemeral declaration group to localize. |
| `factorial-cli.lykn` | Converted `args`, `raw`, and `parsed` in `main` to a body-local group; retained the one-name `factors` binding. |
| `fizzbuzz.lykn` | Retained its one-name `numbers` binding; `bind` avoids a needless nested scope. |
| `collection-folds.lykn` | Converted related `first-value` and `bounds` temporaries to one local group; retained one-name `digits` binding. |
| `geometry-and-units.lykn` | Converted the related result values to a local group. |
| `guessing-game.lykn` | Retained: the transcript and per-iteration mutable state already express the intended lifetime. |
| `in-memory-record-queries.lykn` | Kept the shared module `people` table with a rationale comment; localized helper and query groups. |
| `account-transitions.lykn` | Kept shared module rates with a rationale comment; localized the sequential account snapshots. |
| `closure-objects.lykn` | Kept the closure-captured child snapshot with a rationale comment; localized reproduction and demonstration groups. |
| `goal-planning.lykn` | Localized scenario data/results and branch-only groups; outputs unchanged. |
| `short-circuit-macro.lykn` | Retained module-level `events`, shared by the function and macro. |
| `fetch-sequential-and-concurrent.lykn` | Localized the URL/result group; retained the one-name async `read-body` binding and preserved request ordering. |
| `message-channel.lykn` | Localized the channel/ports; kept protocol-step binds and `try/finally` cleanup order. |
| `message-counter.lykn` | Localized the callback-owned counter cell and outer channel group; retained ordered request/reply steps. |
| `fish-messages.lykn` | Localized the related captured `id`, `species`, and `children` values and outer channel group; retained request sequencing. |
| `handler-replacement.lykn` | Kept the shared mutable handler cell in the closure; localized dispatch and before/after results around replacement. |
| `message-ring.lykn` | Localized `message`, `hops`, and `remaining`, plus outer channels; retained `try/finally` close order. |

The 13 edited lessons preserve the published run recipe. Church
numerals, FizzBuzz, the guessing game and the short-circuit macro
remain appropriate examples of their existing forms. The accepted
formatter golden versions are identified by their historical
Project 10 handoff pins; a new reviewed formatter baseline may
adopt these later sources.

## Other surfaces

| Surface | Disposition |
| --- | --- |
| Surface browser inline, macros, and external app | Group related DOM/render values inside let and preserve actual output. The quote example documents its wider callback scope. |
| Main surface lesson | Explain why the module value is shared. Compiled JavaScript matches the release byte for byte. |
| Kernel examples and raw kernel instructional fences | Preserve the JavaScript-facing syntax and the declaration roles being taught. |
| Conditional, typed binding, mutation, declarations and interop lessons | Retain intentional single/surrounding declarations, ordered state transitions and explicit host operations. |
| README, core idioms and Lykn skill | Add the current let rule, local sequential scope and mutation explanation. Require a short explanation for a related module group that needs wide scope. Independent module declarations require no routine comment. |
| Legacy surface threading lesson | Preserve the exact release source after reproducing its first-block runtime failure. The [threading discovery](../../../backlog/discoveries.md) records the independent repair obligation. |

Verification covers the actual 17 CLI runs and four browser lessons.
[Final verification](../cdc-verification.md) carries the exact
source pin and evidence.
