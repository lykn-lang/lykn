# LS-04 local signatures

## Source readback

Read [assignment](../cc-prompt-ls04.md), [ledger](../ledger.md),
[boundaries](../../artifacts/s02b-boundaries.md) and
[stored signatures](../../artifacts/stored-signatures.md). Source is
`lang/.worktrees/p21-a01-callbacks` on `codex/p21-a01-callbacks` at `4d6dcb27`.

In `packages/lang/expander-core.js:3350`, activation checks top-level exact
binds. At 4549 local classification recognizes generic-owner annotations;
at 4320 and 5310 the do/let paths install local facts. At 5528 fixed
registration and the existing contextual function inference supply the
signature and guard lowering. The native stored-use visitor at 1575
replaces local bind facts with any, while `check_initializer` at 2040
already checks exact function evidence. Reuse the existing lexical paths,
preserve initializer order and finite provenance, and keep LS-05 separate.

## Canonical slot correction readback

Read [correction](../cc-prompt-iteration03.md), plan and ledger. In
`resolver.rs:759–840` single, grouped and let slots drive resolution at
`resolve_scoped_let` and `resolve_grouped_bind`. In `binding.rs:465–485`,
`:699–735` and `:973–1017` independent keyword-only slots misidentify list
annotations. `ast/sexpr.rs:20–30` reserves BindingDef for definitions.
The shared slot decomposition serves both clients, keeping sequential
initializer scope and the caller's completeness checks. Definitions and
unresolved names must not dispatch as callable references.
