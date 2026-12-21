# Independent pinned Canopy consumer check

CDC context `/root/f1_promotion_cdc`, 2026-12-21.

Scope is exactly three tracked files exported by the root reviewer from
Canopy `sse+htmx/main`, local source pin
`0eae82015a8965c1ea714356e0656af950d8ea06`:
`services/canopy-web/static/{campaigns,login,stream}.lykn`.
The source pin/export attribution is supplied by the root reviewer. I read
all three actual exported files in full, then independently checked relevant
form spellings and quote shorthand using `rg`. This is source inspection,
not a reader/expanded-AST or runtime test. No content outside these three
tracked files was inspected for this consumer check.

| File | Lines read | Generic/type declaration | match | if-let / when-let | Quoted code or macros |
| --- | ---: | --- | --- | --- | --- |
| campaigns.lykn | 543 | None | None | None | None |
| login.lykn | 121 | None | None | None | None |
| stream.lykn | 28 | None | None | None | None |

All 692 source lines were inspected. The files use ordinary `if`, with
`campaigns.lykn` additionally using `?` for value selection. These are ordinary
conditional expressions, not conditional patterns. The UI/DOM state mutations
target cells, ordinary objects or host objects; there is no local declared
ADT owner or case-field migration to assess in these files. No `kernel:match`,
`quote`, `quasiquote`, quote/backtick shorthand or local macro declaration
was found. Login's two Firebase module imports remain ordinary host-module
imports; this inspection does not assert imported module internals.

SHA-256 of inspected exported inputs:

```text
b2b8f5383a0c724853e47d2f5498c898f72152df168363a25b303717666997b9 campaigns.lykn
b07721ef07aae6915e495e4d2e90a526d4a800fbe72cc7590d62f97a7d084adc login.lykn
240aeb0cdd2a4b19760dbc8b9a42a065d8848559a27d674962fb14ec58a96d93 stream.lykn
```

Disposition: preserve these three actual consumer surfaces as regression
inputs; no L3 applied-pattern migration site was observed. Root owns actual
compiler checked-emission evidence. No browser application testing was
performed or requested. No conclusion covers other Canopy files, worktrees,
branches or deployed behavior.
