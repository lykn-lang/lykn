# Published release preflight for Slice 11

2026-12-17. GitHub confirmed release
`538b90af405aacf077c5442bc3ebb92ad1c7fb8c`, tree
`fef9ad4e2aab1fb0ab43c7e854e36f41b3d00f64`, and Book main
`37cf4340380adfa5a78416467f90a446bdf2b6c8`. The repository-owned
source reference is the clean `release/0.6.x` worktree at
`/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`. The actual compiled
binary and source compiler routes used the equally pinned
`codex/promote-s10-d28-release` worktree at
`/private/tmp/lykn-s10-final-composition/source`. The existing
optimized Lykn 0.6.0 executable SHA-256 was
`4033aad6ff81fb2a2f5e0cf7c8fc7302c928db2ec56186bb401ffa7c9e7f61a4`.
Deno was 2.9.6. [Exact baseline CI](https://github.com/lykn-lang/lykn/actions/runs/50007258961).

## Direct replay of current behavior

Root ran eight real Lykn sources. Each passed `lykn check` and
compiled in native checked, native stripped, public Source and
browser compiler modes. That is eight checks, 32 successful
compilations and 32 subsequent runtime evaluations. Sixteen runtime
evaluations exited 1 for the failures and TDZ control below. The other
sixteen exited 0, including behaviors the nominal feature must
change. The browser assessment here used the actual browser compiler
entrypoint and executed its result in Deno. It did not exercise a DOM.

| Witness | Observed runtime across all four modes | Slice 11 use |
| --- | --- | --- |
| [qualified construction](witnesses/qualified-construction.lykn) | `ReferenceError: Parcel is not defined`. The call emits as `Parcel.Packed(7)` while the declaration defines flat `Packed`. | Establish a same-unit namespace, both kinds of case and the zero-field singleton. |
| [qualified nested pattern](witnesses/qualified-pattern.lykn) | Prints `fallback`. The root uses qualified tag text while the transitional flat constructor emits the unqualified tag. | Migrate the producer and nested pattern together and require an actual successful inner binding after a false guard. Keep the wildcard and add wrong-owner and unreachable-inner controls. |
| [qualified conditional patterns](witnesses/qualified-conditionals.lykn) | Prints `if-let fallback` then `ordinary 7`. The qualified `when-let` body is never reached. | Pair qualified conditional success and wrong-owner controls with the existing ordinary nil-binding behavior. |
| [named guard](witnesses/nominal-guard.lykn) | Prints `declared 7` then `plain 8`, even with checks enabled. | Establish that the corresponding plain object throws in checked mode. Keep the stripped control and a separate nonstrippable match rejection. |
| [ordinary member](witnesses/ordinary-member.lykn) | Prints `7`. | Protect ordinary member access from ADT-specific diagnostics and lowering. |
| [qualifier TDZ](witnesses/qualified-tdz.lykn) | `ReferenceError: Cannot access 'Later' before initialization`. Empty stdout confirms the argument did not run. | Preserve the ordering and add a late-qualifier positive control so a missing namespace cannot masquerade as a named TDZ. |
| [prelude runtime](witnesses/prelude-runtime.lykn) | `ReferenceError: Some is not defined`. | Preserve the separate library issue and migrate statements or examples that assumed a builtin runtime. |
| [reserved tag field](witnesses/reserved-tag-field.lykn) | `Error: match: no matching pattern`. Native output writes both `tag: "Filled"` and the supplied `tag` property. | Reject a reserved data field during checking and both modes of compilation. Retain this previously reported witness. |

Run each file with `lykn check`, then `lykn compile <file> -o <output>`
and `lykn compile --strip-assertions <file> -o <output>`. Run the
[Lykn route driver](witnesses/compile-source-route.lykn) after compiling
it with the same Lykn binary. For the measured public and browser
routes, use an import map on the pinned checkout mapping `lang/` and
`browser/` to canonical `packages/lang/` and `packages/browser/`,
with the project Astring specifier. Invoke the resulting driver with
the input, output and `public` or `browser` arguments, with read
permission for that witness and write permission for its output.
Execute the four generated ESM files with Deno and record stdout,
stderr and status separately. The preflight relies on the earlier
exact-release canonical and hosted results for the full suite.

Luna 6 High separately confirmed ordinary member lowering of qualified
cases, missing runtime namespace, a generic tagged-object guard,
and acceptance of a qualified unknown case and over-applied case in
native compilation. Native declaration rejects duplicate short case
names in separate types on this release. These observations identify
additional before/after fixtures. Luna also inspected native output
that lacked qualified payload binding and confirmed public output
still compared qualified tag text. The initial native `lykn run`
attempt hit a write restriction in the read-only source checkout.
Luna executed the native emitted file from scratch instead.
Sol 6.1 High independently reviewed
the accepted scope, domain/source boundaries and Book delivery.

## Preparation and remaining design checks

- Native analysis retains typed local fact stores in
  `analysis/local_types.rs` and `analysis/lexical_owners.rs`. Match
  checking and current runtime construction/dispatch/guard emission are
  in `analysis/match_check.rs`, `emitter/forms.rs` and
  `emitter/type_checks.rs`. Reuse the existing inputs rather than
  deriving new owner identity from case spelling.
- The public frontend stores its private unit facts in
  `packages/lang/surface-type-context.js`. `classifier.js` emits the
  current types and `surface-helpers.js` contains pattern and guard
  consumers. Preserve public expansion, fragment and finalizer behavior,
  including separately lowered conditional pattern consumers in native
  and public. Pair embedded mirrors with canonical files.
- Static inspection found builtin annotation precedence on both routes
  (`analysis/lexical_owners.rs:417` and
  `surface-type-context.js:57`). The scoped recommendation preserves
  it and requires an actual mixed value/annotation alias witness before
  activation.
- Use the accepted protected host contract as recorded on the pinned
  source in `docs/host-contract.md`. Preserve protected roots, hygienic
  lexical shadowing and normal loader constraints. The S01 description
  of the earlier, narrower contract is historical.
- The preliminary search used line-start `type` and inline export/type
  forms in `.lykn` and `.lyk` files under packages, lib, examples,
  test and crates. It returned 12 candidate files. The analogous
  Markdown search found 16 Book pages. A separate short Option/Result
  spelling search found 11 source-file candidates. These counts
  exclude uses without declarations, compiler tests containing source
  strings, multiline forms and macro-expansion discoveries. They size
  the census and are not migration denominators. Classify actual uses
  and code fences before changing emission.

## Book baseline

The pinned compiler with the pinned Book passed all 24 `lisp` fences
across nine files, with zero skipped: §§10.1–10.8 and §14.3. This gate
does not show a working implicit Option/Result runtime. The separate
runtime witness reproduces the missing `Some` binding. The
[Book delivery map](book-delivery.md) requires self-contained executable
examples, actual stdout, and expected-failure tests so a compilable
fence cannot stand in for a working complete program.
