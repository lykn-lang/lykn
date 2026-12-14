# S10 first assignment — builtin runtime guard parity

The [S10 plan](slice-plan.md) assigns TB-01 and the applicable
consumer portion of TB-04. Start from clean published
`7a5db68775731931c081119860bc5557715a4cdc`, tree
`3533955391cfd259c95e7c7e3f5613b960f708fa`, on
`codex/adt-typed-boundaries` in `.worktrees/contract-predicate-lowering`.
Luna 6 High implements. Sol 6.1 High independently reviews.
Read source `AGENTS.md`, the repository Lykn skill and type/async
guides, the S10 ledger, [S01 contract](../slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md),
and [B2 owner preparation](../slice03-local-qualified-nominal-core/artifacts/b2b-owner-unit-preparation.md).

## Implement the existing predicates

- Compare `crates/lykn-lang/src/emitter/type_checks.rs::build_check`
  with `packages/lang/surface-helpers.js::buildTypeCheckFor`.
  Native already has a dedicated `:promise` check and public already
  uses `typeof` for `:symbol` and `:bigint`. The missing branches
  currently fall through to the ordinary tagged-object predicate.
- Extend those existing builders on their normal paths. Align native
  `:symbol` and `:bigint` with the public primitive checks.
  Align the public `:promise` check with the existing native
  non-null object and `instanceof` predicate using the compiler-owned
  Promise reference already in the public kernel writer. Preserve the
  boundary error class, site-specific labels, ordinary named-type
  fallback, and static literal admission. Keep source binding and
  owner resolution, exported APIs and assertion-policy entry points
  on their existing paths. Mirror any delivered JavaScript module
  under `crates/lykn-lang/embedded/packages/lang/`.
- Keep Promise semantics based on the existing native constructor test.
  A tagged object or thenable alone does not pass. Test that the guard
  does not read the `then` property or let a user-local spelling of
  Promise capture the compiler reference. Use the existing host
  hygiene rules. No new protected slot is needed for an already
  supported compiler-owned reference. Keep `:void`, nested selector
  capture, and nominal guard activation in their named assignments.

## Replay actual boundary behavior

- Reproduce each gap at the baseline before editing it. Use the same
  real supported Source spelling across native and public where
  available and preserve baseline source, generated output, exits,
  and runtime receipts. Test real symbol, bigint, and Promise values,
  wrong primitives and tagged objects, null, and a thenable with an
  observable getter. Show that wrong values fail the guard before a
  following body effect. Keep tagged-object fallback controls for
  today’s named types. A typed bind of a directly classified literal can
  skip the runtime guard. Use a call or other nonliteral value producer
  when the assertion needs to reach the runtime predicate. Exercise
  `:returns :promise` in a synchronous function returning a Promise.
  An async wrapper's resulting Promise can instead be checked by a
  typed bind at its call site. `test/fixtures/async-expression-values/E3-promise-value.lykn`
  uses `:returns :any` and proves only the existing async-value behavior.
- Inventory producer routes through the existing helpers. Use actual
  parameter and return checks, scalar and grouped typed bind, case
  fields, and admitted generator yields. Exercise additional admitted
  simple, default and rest routes only where the changed predicates
  reach them. Exclude typed nested-selector repairs from this
  delivery. The existing fixtures in `test/surface/{type,func,genfunc}_test.lykn`
  and `test/forms/public-generated-names.test.js` provide actual producer
  entry points for field, header, return and yield checks. Keep unsupported
  legacy slots explicit.
- Run native checked and `--strip-assertions` CLI routes and the
  existing checked public, browser compiler, and cold materialized
  routes. A stripped run keeps ordinary source checks and observable
  effects while removing runtime assertions. Do not invent a public
  strip option. Verify mirror bytes and actual M6 census where touched,
  plus focused tests, full `make check`, cited paths and whitespace.
  Preserve failed attempts and make replay possible from exact pins.
- Review repository guides and Book wording for behavior this delivery
  changes. Record truthful examples and Chapter 10 §2 / Chapter 14
  placement for the slice’s paired delivery. Use the real generated and
  executed result as the documentation oracle.

## Source paths and tooling

Production changes are scoped to
`crates/lykn-lang/src/emitter/type_checks.rs`,
`packages/lang/surface-helpers.js` and
`crates/lykn-lang/embedded/packages/lang/surface-helpers.js`.
The paired source regression can use
`test/fixtures/builtin-type-boundaries.lykn` and
`test/forms/builtin-type-boundaries.test.js`, following the existing
actual runtime fixtures. Update
`crates/lykn-cli/tests/macro_dependencies.rs` if adding it to the cold
materialized population. Apply warranted immediate guide changes to
`docs/guides/05-type-discipline.md`. Broader Book and nested projection
work follows the plan. Use only the affected named paths in commits
with both repository trailers after a fresh GitHub sync.

Use Lykn for authored research helpers, orchestration, validators,
evidence processing, JSON, and command construction. Use native shell
and CLI only for direct invocation and simple filesystem lifecycle.
No Python execution is permitted. Ruby, Fennel, handwritten
JavaScript/Node and other substitute research languages are outside
this policy. Existing repository compiler tests remain normal product
checks. Keep generated output in ignored `target/` paths.

Return the clean source/build lease, exact commit and tree, commands and
evidence for Sol. Release promotion and assignments beyond this prompt
retain their separate scope.
