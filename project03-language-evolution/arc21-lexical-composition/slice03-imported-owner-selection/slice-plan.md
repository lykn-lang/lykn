# LC-03 · Imported owner selection

[Arc](../arc-plan.md) · [Ledger](ledger.md) · [Implementation](cc-prompt.md) · [GC-03](../../../project21-functional-composition/arc02-generalised-composition/slice03-imported-composition/slice-plan.md)

2026-12-26. Duncan authorised LC-03 and GC-03 together after [green release CI](../release-9bfb6d09.md).
The endpoint is independent verification and local commits for these
two slices or a specific design or evidence boundary. Keep release
integration of new changes, publishing and the later consumer/Book
handoff separate.

The lead owns design, cross-route checks and Git. Sol 6.1 High CDC
directs and independently reviews Luna 6 High CC in Autonomous Mode.
Use disjoint native and Public implementation contexts for the separate
checkers, producer rebuilds and transports. Coordinate the common
contract first. Use lang/.worktrees/p21-a02-composition on
codex/p21-a02-composition from 9bfb6d09. Plans and durable evidence
belong in lang/.worktrees/planning. Preserve failed attempts, written
handoffs, five correction passes after first delivery, and separate
verification and retrospective records. The lead runs make check,
committed cited paths and pinned Deno 2.7.7 size gate at 122,880 bytes.

Start from [local evidence](../slice02-local-owner-selection/artifacts/local-contract.md)
and [source-backed helpers](../../arc18-imported-helper-evidence/closing-report.md).
Verify how the defining module exports its normal implementation
and how a consumer proves its identity despite aliases and forwarding.
A declared shape, JS binding or unverified interface alone cannot
establish this relation. Preserve the opt-in module compiler boundary
and ordinary browser budget. Reuse verified source wherever possible.
Do not turn a convenience import into an implicit global provider.
