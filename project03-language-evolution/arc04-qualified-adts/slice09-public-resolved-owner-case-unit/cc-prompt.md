# S09 first delivery — unit-owned declarations and cases in public expansion

Implement the first increment in [the S09 plan](slice-plan.md) under
Autonomous Mode. Luna 6 High is CC and Sol 6.1 High is the independent
reviewer. Work in `.worktrees/contract-predicate-lowering` on
`codex/adt-public-owner-unit`, initial source
`1435a8065dedfec3105a372af7f638969e54e775`, tree
`39d01e681f55a92e5d1c1355cf5634c83b42f79d`. Start with the clean pin.
Before committing, fetch and reconcile GitHub `release/0.6.x` through
the coordinator, retain any advanced baseline, and verify the composition.

## Required reading and intake

1. Read source `AGENTS.md`, the repository Lykn guide and the applicable
   JavaScript/Deno and testing guidance. Check the [slice ledger](ledger.md)
   and [S08 promotion](../slice08-native-resolved-owner-case-unit/artifacts/release-native-owner-case-promotion.md).
2. Read the identity/lexical rules in the [accepted ADT contract](../slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md)
   and the public producer/finalizer section in the
   [owner-unit design](../slice03-local-qualified-nominal-core/artifacts/b2b-owner-unit-preparation.md#public-producerfinalizer-boundary).
3. Inspect `packages/lang/surface-type-context.js`, `classifier.js`
   (`emitSurfaceForm`, `emitTypeMacro`, match adapters),
   `surface-helpers.js::compilePattern`, and `expander-core.js`
   (`expandExpr`, `pass2ExpandAll`, `expandWithMacroImports`).
   Inspect `packages/browser/compiler.js` and the matching materialized
   cases in `crates/lykn-cli/tests/macro_dependencies.rs`. Read the B1
   public isolation tests in `test/forms/surface-type-context.test.js`.
4. Record the actual source/consumer census and show how legacy reads,
   registrations, and independent fresh contexts reach those calls.
   Confirm the baseline oracles before editing the affected code.

## Implement

- Use the existing per-expansion `SurfaceTypeContext` to own private
  declaration and case identities. Record declarations only through
  actual admitted `type` emission during Pass 2. Use the fields already
  parsed for both the declared case and emitted constructor. Keep raw
  constructor spelling and field order, the declaration occurrence,
  and the owning unit together. A same-shaped handle from a different unit
  must fail resolution. Reserve normalized keys for their owning namespace
  and preserve existing flat admission and error paths.
- Route existing registered constructor pattern field reads through
  that context's case lookup. Preserve current flat constructor registration
  order and prelude/unknown behavior. Preserve unregistered positional
  fallback, guarded field reads, wildcard non-reads, and plain kernel
  output. Use the admitted flat projection for current match, if-let,
  and when-let consumers without adding a second global spelling registry.
- Keep the first delivery focused on owned declarations and the real
  existing field consumer. S09 later owns lexical per-occurrence requests
  and their whole/fragment finalization. Current expansion and macro
  evaluation remain one pass, with the current import and macro registration
  order. Public API, later S10 typed guards, S11 qualified admission and
  nominal runtime, and Arc06 module and build work keep their recorded owners.

## Verify

- Use matching plain Source and macro-generated declarations and actual
  public whole/fragment and browser compiler calls. Include a registered
  field with a decoy field before it and the matching unregistered
  structural control. Existing B1 examples return the named field for
  the admitted case and the positional decoy for an otherwise equivalent
  missing registration. Confirm both output and actual execution.
- Exercise source-driven owned case payloads and same-shaped foreign
  handles, zero-field cases, two independent contexts, successful and
  failing nested calls, a later fresh call, and copied fragment binding
  Sets. Keep prelude facts without emitted constructor bindings. If two
  cases share a short name, preserve the current flat admission result
  and prove private unit identity independently of that result.
- Count one real macro evaluation per baseline occurrence. Preserve
  a negative for declaration/field discovery that would re-expand a
  macro or consult a later declaration too early. Compare representative
  generated JS or kernel and actual ordinary execution against the exact
  baseline. Treat new private identity facts separately from output parity.
- Mirror every changed delivered public module under
  `crates/lykn-lang/embedded/packages/lang/`. Verify the actual cold
  copied-CLI/mirror path and the materialized public test population.
  Keep the explicit M6 file and test census accurate for changed paths
  and added cases. Run focused public/embedded tests and standard
  `make check` with the normal workspace target and committed citations.
- The scoped production paths are `packages/lang/surface-type-context.js`,
  `packages/lang/classifier.js`, and `packages/lang/surface-helpers.js`,
  with their same-name embedded mirrors. The scoped tests are
  `test/forms/surface-type-context.test.js` and, if its census changes,
  `crates/lykn-cli/tests/macro_dependencies.rs`. Record any needed
  scope change before editing additional paths. Commit only affected
  named paths with the two contiguous repository trailers. Record the
  clean exact pin, focused and canonical evidence, original and retried
  attempts, and boundaries. Return the source/build checkout before
  scratch-only reporting for Sol.

Use Lykn for authored research and evidence tooling. No Python execution
is permitted. Do not substitute Ruby, Fennel, handwritten JavaScript/Node
or another scripting language for evidence tooling. The repository's
ordinary JavaScript compiler tests remain part of the product checks.
