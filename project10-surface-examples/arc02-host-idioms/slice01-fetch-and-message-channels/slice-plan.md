---
project: project10-surface-examples
arc: arc02-host-idioms
slice: slice01-fetch-and-message-channels
status: active
planned-release: null
depends-on: []
---

# Fetch and message channels

Deliver the first host-idiom batch: real sequential/concurrent Fetch over
data URLs, a real one-way and request/reply message channel, and a native
port-driven message counter. Keep the eleven accepted Arc 01 golden files
unchanged. Use the existing Lykn compiler and Deno host APIs.

The Operator accepted the preceding batch and continued the existing
Autonomous Mode. Sol 6.1/high coordinates, with separate Luna 6/high
implementation and review. Source branch is `codex/project10-surface-examples`
in the managed `lykn-project10-surface-examples/lang` worktree at
`80fe82097e211a8db8aefca6ca54f0c012f8cb84`. LFE sources remain pinned to
`0aa820e93bb592a821fe0a50b1db7e8926e56b30`.

The [assignment](cc-prompt.md) and [ledger](ledger.md) specify the observable
effects and layout gate. No new infrastructure or external services. The
Operator reviews these three sources before they become #10 goldens. Source
integration remains a separate action.

## Candidate ready for layout review

The local source candidate is `45af7b2273aaf519f7d677eed8fa84c8c8287d8e`.
It passed independent verification and full `make check`. Read
[the implementation return](closing-report.md),
[the verification record](cdc-verification.md) and
[the layout comparison](artifacts/layout-review.md). The Operator layout
decision remains open before golden adoption.
