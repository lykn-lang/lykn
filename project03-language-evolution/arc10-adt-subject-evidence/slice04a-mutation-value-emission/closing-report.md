# Computed mutation values · local close

2026-12-20. [MV-01–05](ledger.md) accepted on compiler
`e699e8ee9a0e5be8172a03d84b235eef80494849` and Book
`845371499f840e74e993f9c99a499bdc4a5ef2db`. This is the prerequisite
for [the held S05 work](../slice05-mutation-and-escape/dispatch-gate.md).

A statement surrounding a mutation used to determine how its operands
were printed. The single-form emitter now requests a value for the
assigned expression, the symbol receiver and key, and the updater
and extra arguments. The target grammar and ADT analysis did not change.
Grouped mutation behavior remains covered. Guide 00 and the new Chapter
13.2 parcel exercise explain how the selected value affects a write.

## Evidence

- The [existing driver](../slice05-mutation-and-escape/artifacts/dispatch/reset-values.lykn)
  reproduced the predecessor receipt exactly. [Verification](artifacts/verify-dispatch.lykn)
  rejected twelve old native outcomes and accepted all [42 new outcomes](artifacts/after.tsv).
  All 69 additional independent cases passed, including getter, setter and
  updater order, throws, async suspension, computed keys and grouped controls.
  The earlier 256 cases and six Book examples also passed.
- The original 430 source checks (387 accepted, 43 rejected), 981
  documentation programs and 950 emitted modules were preserved. Only
  87 diagnostic streams changed order. [Paired extraction](artifacts/delta.json)
  added one successful run example. Optimized replay on 982 examples
  and 951 emitted modules agreed, with 76 order-only differences.
- Full `make check` passed, including Rust, 1,818 tests with 121 steps,
  and 491 docs. That run began on `6078b831` before a Git trailer
  correction. Its entire tree and parent match the final commit (tree
  `a227e954327e3305c7d2e4614c8fed5ea156236d`). Final-pin build and dist
  passed, including staged htmx, 80 and 139 matching source/staged
  observations, 21 expansion checks, 12 effect checks and ten real package
  checks. No source edits followed integration.
- [Reader checks](artifacts/reader/reader-receipt.md) cover the old syntax
  failure, both native modes, branch changes, Public fences and rendered
  editions. See [independent verification](cdc-verification.md) and
  [retrospective](cdc-retrospective.md) for final acceptance.

## Handoff

[Independent composition](artifacts/independent/composed-witness.json)
used the repaired compiler plus only the previously held S05 patch.
The unmodified S04a compiler still diagnoses the missing case, as it
should at this stage. With the S05 escape rule the original program
prints 17 then 41 in checked, stripped and strict Public output.
This resolves D-2612-MVAL. Repeat the [composed check](artifacts/composed-reset.lykn)
against the final S05 pin. D-2612-RSET and D-2612-LTHR remain separate.
No release, Book main, publication or push occurred.
