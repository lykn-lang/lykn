---
project: project03-language-evolution
arc: arc07-scoped-let
slice: slice03-book-guidance
status: closed
planned-release: unassigned
depends-on: [slice01-surface-compiler, slice02-source-guidance]
---

# Revise the book's binding narrative

Use the separate Lykn Book repository with dedicated local branch
`codex/scoped-let-book`, starting at
`ee850eab204d43ffe431f9813ba1913495b3e214`. Audit the full source, revise
Chapter 4 and its navigation and cross-references. Apply the
[teaching policy and sidebar](../artifacts/scoped-let-design.md#teaching-policy).
Record runnable, distinctly scoped immutable and kernel-mutable examples
with the same name and the Lisp naming decision at the introduction of
surface let. Teach module scope, shadowing, cells and object references.

Build the real mdBook and reproduce all eligible Lykn doctests with
the accepted source compiler. Preserve and report existing exclusions,
interpret baseline failures using real execution, and independently
review exact source and book pins.

## Book base selection

The initial local checkout was `6fefa869` from April. It predated
the 0.6 edition and its doctest wiring. The upstream main observed
on 2026-12-14 is `ee850eab204d43ffe431f9813ba1913495b3e214`, which
contains known edition pin `de0342c`. The dedicated source worktree
fast-forwarded to that exact revision. The original local main
checkout is untouched. Use the latest tree's own book instructions,
fences and toolchain. Prior preflight results from the April tree
serve only to explain why the Book baseline changed.

## Parallel authoring

The independently accepted Slice 01 compiler fixes the language
contract used by the book. While the primary Luna 6/high implementer
repairs release composition in the language worktree, a second
previously assigned Luna 6/high context owns the separate book
worktree and can draft and run focused read-only compiler checks.
This advances a separable workstream without sharing a mutable
checkout or weakening final acceptance. The final baseline comparison,
full doctest sweep and independent review use the corrected exact
Slice 02 compiler. Sol 6.1/high CDC coordinates both workstreams.
The shared independent Luna 6/high reviewer owns acceptance after
each immutable handoff.
