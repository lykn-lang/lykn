# Slice 04 · What may a caller rely on?

**Accepted by Duncan · 2026-12-20.** The integrated design, proof rules
and staged [Project03 intake](../../../project03-language-evolution/artifacts/parametric-delivery.md)
are accepted. The two L0 corrections may proceed in parallel with Book
updates. The review request below records the original proposal.

**Integration proposal · 2026-12-20.** The [frozen outer case](../slice03a-immutable-adt-defaults/artifacts/representation-decision.md)
is settled. The remaining choice is how to carry its guarantee and
generic relationships across a build. This is the design return for
PT-04. No compiler, distribution or default has changed.

## Recommended boundary

* Keep the exact [v1 milestone](../../../project03-language-evolution/arc06-adt-modules-and-library-integration/ledger.md)
  independently testable. Use [interface v2](artifacts/interface-contract.md)
  for scoped parameters, applications and named signatures. Select the
  runtime ABI and profile per defining owner. A barrel can forward both a
  writable reading and a frozen result. It cannot upgrade either one.
* Distinguish **the function can name Result** from **the function always
  returns a Result**. A checked body, all normal exits, actual runtime
  binding and discharged caller obligations justify the latter. Preserve
  argument and callback dependencies. Keep raw JS and missing proof open.
* Give frozen producers a distinct ABI and require managed compatibility
  selection before effects. Keep the original identity through aliases,
  keep argument types erased and never freeze imported values. No legacy
  reader is assumed to understand a future version. Gate distribution on
  actual installation evidence.

## Evidence and handoff

The [independent assessment](cdc-verification.md) found no material
design blocker at planning `4ac06b1b` and Book `bd3b0d7`.
The [retrospective](cdc-retrospective.md) records what to preserve.

The [independent preflight](artifacts/replay.md) distinguishes real local
exports from the planned graph. Release `c2fdff16` passed all 29 tests
across `test/forms/{public-adt-exports,public-adt-subject-evidence,qualified-adt-guards,qualified-adt-pattern}.test.js`
using Deno 2.9.6, the release `project.json`, cached dependencies and
read/write plus Deno subprocess permission. The independent 17-test
subset overlaps. The [Book receipt](artifacts/book-receipt.md) records
the experiments and both renders. These results cannot verify a future
interface or compatibility selector.

The [CC return](cc-return.md) provided the initial design. Integration
moved the runtime ABI into each owner, clarified the separate proof
receipt, and restricted optional dependency exclusion to unreachable
packages. The [consumer matrix](artifacts/consumer-matrix.md) and
[acceptance cases](artifacts/acceptance.md) define future tests.
The [Project03 intake](../../../project03-language-evolution/artifacts/parametric-delivery.md)
assigns each compiler change and its Book lesson. Begin with two
independent migration checks for silently dropped list returns and
malformed function heads. LI-01 can progress beside local work.

**Review requested.** Accept the interface, proof boundary and staging
as design inputs. Keep implementation, activation, package publication
and the Book release separate. A delivery report must name actual pins
and measured costs before it can claim compatibility.
