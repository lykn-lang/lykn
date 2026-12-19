---
project: project15-named-options-and-filesystem
arc: arc01-macro-import-parity
slice: slice01-explicit-macro-exports-and-aliases
status: closed
version: "1.2"
depends-on: []
---

# Explicit macro exports and aliases

Fix the observed portable import break in the native path with the
existing public Source behavior as the comparison. Recover the
current authored macro and loader contracts and explicitly disposition
native legacy bare-only imports (the encoded-file-url test imports one).
The public compiler already provides explicit export and alias
behavior; change it only if a discriminating control requires
coordinated parity. Preserve private helper and imported macro identity,
including checked aliases and no accidental duplicate/overwrite.
Keep native surface directive and runtime-import behavior intact;
the surface macro alias marker must refer to the original implementation
rather than the call-site alias. Confirm what actual consumers require.

Source task branch codex/named-options-fs, .worktrees/named-options-fs,
base 44630d6c93f9e0a162894435f075a72b386a495e. Luna 6 High CC,
separate Sol 6.1 High CDC in Autonomous Mode. Source and planning
mutations remain separated, root owns Git sequencing. The exact
[feasibility inventory](artifacts/feasibility.md) is the starting evidence.
Current assignment [cc-prompt.md](cc-prompt.md). Ship a candidate
with direct real native/public regressions, native existing tests,
canonical make check, actual package/delivery checks and guide
accuracy. Accept only after independent replay. Runtime/builder named
options, await validation and general macro evaluator design have
separate owners.

Duncan's explicit examples/guides/Book amendment and the preliminary
Book census establish the idiomatic `alias` spelling already used by
ordinary imports. [Iteration01](cc-prompt-iteration01.md) supplements
the initial assignment with `(alias original local)` for macro
imports on both engines, retaining `as` compatibility, real negative
and positive tests and immediate guidance. The preparation review
independently reproduced the eight-way echo matrix and the public
malformed four-part alias acceptance. Full Book work follows Arc04.

Independent Sol 6.1 High accepts bounded S01 at source
`26d9863974cbff9b4b46657039aac437018636c6`, tree
`ca51e681fef18d0ab184e130960696af28ed75a3`. All four scoped
rows are verified, including the deliberate EX-03 carryover:
distinct same-named surface modules fail in native and work in
public. [S02](../slice02-surface-macro-instance-identity/slice-plan.md)
owns that exact residual. See [verification](cdc-verification.md)
and [retrospective](cdc-retrospective.md). Arc01 remains active.
