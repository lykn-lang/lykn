# S10 delivery 01 — capture nested object selections in an existing clause body

This targets an increment of [TB-02](ledger.md) on
`codex/adt-typed-boundaries` in `.worktrees/contract-predicate-lowering`.
Begin at independently accepted builtin-guard source
`683a1cc4edf2a6f9be2020825daded2604c0331c`, tree `9acb009097dce65be3628f6acfcb52182128b753`. Luna 6 High implements and Sol 6.1
High independently reviews. Read source `AGENTS.md`, the repository
Lykn skill, the [nested projection design intake](artifacts/nested-projection-design.md)
and its exact baseline replay. Preserve the original release and
builtin evidence.

## Implementation

In actual multi-clause source `func` only, the selected clause's
parameters already destructure in ordered declarations inside the
same lexical clause block. That is the supported lowering boundary
for this delivery. Single-clause function formals, anonymous and
generator callables and typed selector paths through an array
iterator remain recorded TB-02 work.

- Keep arity, dispatch selection, ordering, overlap checks, ordinary
  fallthrough and no-match behavior. Work on the point where
  `crates/lykn-lang/src/emitter/forms.rs::emit_func_multi`
  and `packages/lang/classifier.js::buildMultiClauseFunc`
  bind actual arguments after selecting a clause. Use the existing
  parsed parameter shapes and helpers.
- For an object parameter whose paths to the nested typed selectors
  go through object patterns, capture the actual argument once.
  Emit ordered one-property ObjectPattern declarations in the same
  clause block, reusing existing normal patterns for unaffected
  subtrees. Keep all user bindings there, without stage-local blocks.
  Repeated keys represent separate selected occurrences and retain
  their separate reads. Capture each selected typed nested value through the
  actual property key into a compiler-private binding and descend
  from that binding. The original selector remains a data key and
  diagnostic label. User leaves and defaults keep their exact
  lexical visibility, including later binding TDZ and earlier
  leaf references. A subtree crossing an iterator with further
  typed selectors keeps its current lowering, as do all unrelated
  callable paths.
- Keep all setup before full parameter guards and before user
  body or contracts. Descendant checks retain their existing order.
  Add the parent guard against the captured value in the existing
  post-initialization guard phase. Reuse the existing predicate and
  error builders. Native stripped mode omits runtime checks while
  preserving property reads, defaults and the rest of the program.
  Reuse the original intact native pattern on the stripped path when
  a capture would only be used by its omitted guard. Existing array
  subtree bindings without further typed selectors
  stay intact, so their iteration and abrupt cleanup still use the
  native JavaScript binding pattern.
- Generated capture symbols must be compiler-owned and absent from
  public source resolution. Preserve accessor read counts and thrown
  foreign errors. Do not add new public options, ABI, grammar,
  host dependencies or runtime library code. Do not change named
  type semantics or use S11 nominal activation to mask missing
  value capture.

## Verification

Replay both actual backends on the object-clause witness from the
baseline packet. Preserve property/default ordering and require one
read of each selected property, including nested defaults that read
earlier leaves. Check a valid selected value against an unrelated
outer variable of the same spelling, a wrong selected value against
a misleading valid outer variable, a getter that throws, and an
effectful later default on a rejected guard. Check repeated selector
occurrences and a forward default reference that must remain in TDZ.
Verify the body executes
only for accepted checked values. Run actual native checked and
stripped, public, browser and affected cold materialized paths,
retaining an unaffected clause and an unchanged iterator-subtree
case. Keep native and public generated output and raw execution
receipts. No new multi-clause default/rest admission. Run focused
checks, full standard `make check`, mirror comparison, cited paths
and whitespace.

The implementation paths are
`crates/lykn-lang/src/emitter/forms.rs`,
`packages/lang/classifier.js`, `packages/lang/surface-helpers.js`
and their same-name public mirrors under
`crates/lykn-lang/embedded/packages/lang/`.
Product regression paths are
`test/fixtures/nested-clause-boundaries.lykn`,
`test/forms/nested-clause-boundaries.test.js`,
`crates/lykn-cli/tests/contract_predicate_lowering.rs` for the native
shared-fixture route and `crates/lykn-cli/tests/macro_dependencies.rs`
if adding independent cold materialized coverage. Preserve the prior
M6 denominators separately from any new test.
Only touch the named affected paths. Check the real passing
examples against the slice's Book and guide handoff.

Write research helpers, orchestration, JSON, validators, evidence
processing, and command construction in Lykn. Use shell and CLI for
direct invocation and simple filesystem lifecycle only. No Python
execution is authorized. Do not substitute Ruby, Fennel or
handwritten JavaScript/Node for evidence tooling. Existing repository
compiler tests are normal product checks. Keep generated outputs
under ignored build paths.

Coordinate a fresh GitHub sync before committing named paths with
both repository trailers. Return the exact clean source/build lease
and raw evidence for Sol. Successful acceptance here leaves TB-02
open for the remaining formal-parameter and iterator cases.
