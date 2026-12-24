# PG-07 correction 01 · Open generic matches

Follow the [acceptance assignment](cc-prompt.md). At `438fdc2a`
both native modes accepted a foreign ESM call result with either
an incomplete or an apparently complete set of generic Receipt
clauses. Adding a wildcard ran the foreign branch. Typed payload
rejection does not satisfy the coverage rule. The ordinary ESM route
uses a local generic family. The managed module route rejects unmapped
inputs and has separate proof for imported owners and helper returns.
Apply the [existing decision](../artifacts/exhaustiveness-contract.md)
to top-level generic constructor patterns on these routes. Keep the
broader non-parametric migration separate.

## Scope and migration

Use the new Project03 compiler worktree lang/.worktrees/p03-pg07-fallback
on codex/p03-pg07-fallback, with base `438fdc2a`. Book trial work
belongs to .worktrees/p03-pg07-book, codex/p03-pg07-book at `d805d824`.
Release and Book main stay untouched. Coordinator handles Git,
documentation, combined checks and receipts. No publication.

Preflight inventory from the promoted trees is under lead/census
in the acceptance packet. It finds 117 Lykn, 37 guide, 131 Book and
842 embedded test/source lines matching the declaration or match
search, before classifying them. These are candidate lines, not
distinct programs. Direct generic Lykn declarations are in
result-pipeline and imported-receipts. Relevant chapters include
10, 14 and 16. Exercise all runnable sources, guides and Book fences
as a second check on multiline and generated inputs. Keep every
already proved case accepted. Migrate only genuinely open examples,
using an intentional fallback with a visible result. Never add a
blanket catch-all to avoid a failing proof. Preserve earlier failures
and the capability distinction between a verified implementation and
a neighbouring declaration.

## Checks

- Require an unguarded catch-all for an unproved match using generic
  owner patterns. Cover direct foreign calls, aliases, copied shapes,
  shadowed helpers, explicit any, a guarded wildcard and a real
  fallback. A binding counts when genuinely irrefutable. Verify
  runtime fallback. Do not infer proof from pattern spelling.
- Keep proved direct, forwarded and verified helper results valid,
  retain specific missing-case and wrong-owner errors. Separate owner
  from live payload evidence. Do not diagnose a lost payload as loss
  of an independently proved owner. Preserve lexical identity,
  guarded coverage, direct and nested positions, checked and stripped.
- Use existing analysis and resolved pattern information. No ABI,
  new grammar, general open-JS policy change or widening the 112 KiB
  budget. Document anything the bounded correction cannot prove.

Luna 6 High CC native owns Rust and Rust tests under crates excluding
embedded files. Luna 6 High CC Public owns packages/lang, corresponding
embedded mirrors and JS product tests. Isolate scratch in
target/pg07/native and target/pg07/public. Independently rerun on
Sol 6.1 High CDC with real ESM and the acceptance packet. No delegated
Git writes. Use Lykn for all authored helper, orchestration, validator,
JSON and evidence logic. No Python execution or parity exception,
Ruby, Fennel, handwritten JavaScript tooling, Node or shell scripts.
Direct CLI and filesystem lifecycle only. Product changes and
regressions use the repository's implementation and test languages.
