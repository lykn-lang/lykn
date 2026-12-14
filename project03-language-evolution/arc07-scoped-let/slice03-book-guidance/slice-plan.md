---
project: project03-language-evolution
arc: arc07-scoped-let
slice: slice03-book-guidance
status: planned
planned-release: unassigned
depends-on: [slice01-surface-compiler, slice02-source-guidance]
---

# Revise the book's binding narrative

Use the separate Lykn Book repository with dedicated local branch
`codex/scoped-let-book`, starting at
`6fefa869081dfebccfd63add862684916b04ce5a`. Audit the full source, revise
Chapter 4 and its navigation and cross-references. Apply the
[teaching policy and sidebar](../artifacts/scoped-let-design.md#teaching-policy).
Record runnable, distinctly scoped immutable and kernel-mutable examples
with the same name and the Lisp naming decision at the introduction of
surface let. Teach module scope, shadowing, cells and object references.

Build the real mdBook and reproduce all eligible Lykn doctests with
the accepted source compiler. Preserve and report existing exclusions,
interpret baseline failures using real execution, and independently
review exact source and book pins.
