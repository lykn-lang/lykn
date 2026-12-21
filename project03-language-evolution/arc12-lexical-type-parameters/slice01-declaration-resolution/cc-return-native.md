# L1 Rust compiler CC return

## Scope

Implemented and reviewed the L1 declaration-only parametric type path in the Rust compiler. Changes cover source classification, resolved generic graph retention and validation, strict native check/compile integration, runtime and declaration erasure, and focused Rust regression tests. No commits were created.

## Changes

- Generic type heads and recursive field applications retain binder order, source spans, and declaration-local owner/slot identities.
- Strict direct-declaration modules resolve builtins, monomorphic owners, generic applications, and exact parameter references; validate arity, kind, duplicates, void, regular self-recursion, and inter-owner cycles.
- Generic declarations are erased from JavaScript and `.d.ts`; co-declared monomorphic declarations keep the existing path.
- The post-expansion declaration gate runs after name resolution and uses `as_form_head`, preserving a lexically shadowed `type` call. A CLI role-control regression covers the reported macro/shadow case.
- The retained graph regression asserts forward application target identity, the exact outer parameter slot, and distinct identities for equally named binders in sibling declarations.

## Verification

- `cargo fmt --all -- --check` — passed before the final small graph assertion expansion; `cargo fmt --all` was run after that expansion.
- `cargo test --offline -p lykn-lang --lib` with the configured Deno path and cache, escalated for real subprocess access — 1,378 passed, 0 failed. This run preceded the final stronger graph assertion expansion.
- `cargo test --offline -p lykn-cli --bin lykn strict_parametric -- --nocapture` with real Deno access — 5 passed, 0 failed. Included invalid graph routes, erasure, lax legacy behavior, ordinary role controls, and the macro/shadowed `type` control.
- `cargo clippy --all-features --workspace --all-targets -- -D warnings` with offline Cargo — passed after the final graph-test assertion change. This compiles all test targets but does not execute the strengthened graph test.

The parent requested that the source worktree be frozen while canonical checks run, so the final strengthened graph test was not executed independently after its assertion change. Clippy confirms it compiles. No fake CLI or test substrate was used.
