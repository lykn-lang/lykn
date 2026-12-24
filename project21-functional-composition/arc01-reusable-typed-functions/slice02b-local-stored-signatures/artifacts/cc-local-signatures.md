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

## Validation and superseded candidates

The first meaningful JS candidate measured 843,668 raw, 389,363 minified
and 114,900 gzip bytes, exit 2. The separate activation scanner measured
845,901 / 390,434 / 115,202, exit 2. It was replaced with private observation
of the canonical binding walker after lead authorization. The coherent
candidate measured 843,202 / 389,119 / 114,941, exit 2, 253 bytes over the
unchanged 114,688-byte cap. Product JS remains unchanged after that witness.

The initial focused native run failed with exit 101 on a stale embedded
mirror. Explicit `make refresh-embedded-compiler` and a full directory
comparison resolved it. The grouped/let test then failed before the native
lexical repair. Focused JS passed 44/44 after the generic-let and finite
erasure fixes. Native module tests passed 78/78, then 79/79 after adding
generic-let coverage.

The 3c2c and fc890a native candidates are superseded. The generic-let
regression failed 1/1, and diagnostic inspection showed an initializer
incorrectly tagged BindingDef. The temporary tag allowance passed tests but
was rejected by lead because definitions cannot dispatch. The shadow test
also initially had an extra closing delimiter, which was corrected. The
canonical repair fixes the resolver and binding walker instead, with no
BindingDef or Unresolved dispatch allowance.

Final focused results with the canonical repair

- `cargo test -p lykn-lang --lib resolver::tests` passed 42/42.
- `cargo test -p lykn-lang --lib binding::tests` passed 42/42.
- `cargo test -p lykn-lang --lib analysis::parametric_construction::tests`
  passed 79/79.
- `deno test --config project.json -A test/forms/parametric-callables.test.js
  test/expander/binding-walker-parity.test.js` passed 44/44.
- Full mirror comparison and `git diff --check` passed. Touched Rust files
  were formatted. CC did not rebuild or replace the native CLI.

SHA-256 at the canonical freeze

| Path | SHA-256 |
| --- | --- |
| `packages/lang/binding.js` and embedded mirror | `baaeea1197e8653e73310bde5ab30ba9b95a229604543ec7732a8cc25afd372e` |
| `packages/lang/expander-core.js` and embedded mirror | `a66d2599ea7ca0a8aeb0ad00bdf1fc191665ac46ff77b4a830fab4571b349ac4` |
| `crates/lykn-lang/src/binding.rs` | `f31777050e22761dc427438ae666236540c5f90b595287061fe331ecdbc7cebf` |
| `crates/lykn-lang/src/resolver.rs` | `15b7da4e48fab568297e6a51ccd834753c42452942c9cf1588f3b3c1b32988a0` |
| `crates/lykn-lang/src/analysis/parametric_construction.rs` | `14804a038716785619e23d415577ad8ea15c4cbf541ff4b38e9313f88166ea06` |
| `test/forms/parametric-callables.test.js` | `d9733372472413291225d19d92d5e9e9977afb0787126ffa5f87fe47c761257b` |
| `test/expander/binding-walker-parity.test.js` | `664ea7b70b5bfe1e81d710e3cda51d0ce6e14487a9e2982672600573e1d783d0` |

Functional candidate remains proposed pending independent replay and lead
full gates. Size remains open for separate bounded work.
