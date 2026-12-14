---
project: project10-surface-examples
arc: arc02-host-idioms
status: active
planned-release: null
depends-on: [arc01-core-language-lessons]
---

# Host idioms and corpus handoff

Demonstrate the six host lessons in the [source inventory](../source-inventory.md)
with the existing Deno runtime and native JavaScript APIs. Keep each lesson
independent. Use the accepted Arc 01 layout conventions as the starting point.
Review every batch with the Operator before adopting it for #10.

| Slice | Deliverable | State |
| --- | --- | --- |
| [01 · Fetch and message channels](slice01-fetch-and-message-channels/slice-plan.md) | Sequential/concurrent Fetch, one-way and round-trip messaging, and a message counter | Closed locally |
| [02 · Ring, fish and handler replacement](slice02-ring-fish-handler/slice-plan.md) | A finite message ring, state over a port, and switching a first-class handler | Active through layout review |

The existing runtime supplies Fetch, Promise, and MessageChannel. Data URLs
provide deterministic Fetch inputs, with no external server. Port examples
opportunistically demonstrate communication within one process. Source runtime
dependencies and BEAM process features are outside the arc. Retain the
separate [arc ledger](ledger.md), local integration boundary and full corpus
check before closure.

The Operator authorized remaining portable examples with Sol 6.1/high CDC
and Luna 6/high for implementation and independent review. The source home
is the existing `codex/project10-surface-examples` task worktree, beginning
this arc at `80fe8209`.

## Version history

- 2026-12-13 v1.0. Opened the two host-idiom batches after Arc 01 acceptance.
- 2026-12-13 v1.1. Froze the first host layouts on the rebased source branch
  and opened the final three lessons through their layout gate.
