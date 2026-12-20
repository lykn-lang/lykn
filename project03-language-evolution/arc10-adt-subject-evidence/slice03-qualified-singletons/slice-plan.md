---
project: project03-language-evolution
arc: arc10-adt-subject-evidence
slice: slice03-qualified-singletons
status: complete
version: "1.1"
---

# Stable qualified singleton subjects

2026-12-20. Follow the [arc](../arc-plan.md), [S02 acceptance](../slice02-immutable-local-bindings/closing-report.md), [assignment](cc-prompt.md) and [ledger](ledger.md). Start from private compiler `c63d5f8bbccd21be502a674738a712ef936c2a0b` and Book `2070462cf7d5d9321889fc7aa6af8a7667883bd2`. Continue under the operator’s automatic authorization through S06. No publication.

## Contract

Use the resolved local namespace and the exact post-expansion value occurrence. Accept a zero-field case as a value in place and through the S02 binding chain. Cover its full family, including fielded siblings. Distinguish a namespace alias, fielded constructor function, zero-argument call, same name on another owner, copied shape and unqualified legacy layout. Keep S02 scope, capture and effect boundaries. No production layout change.

Four previously inventoried direct member matches need particular attention. See test/surface/type_test.lykn for the complete Option family and test/fixtures/semantic-roles/adt-pattern-correctness.lykn for Option and two ZeroForms fallbacks. Check all other inputs too. D-2612-MIXZ is a separate mixed-layout runtime defect.

## Paired Book

The [identity witness](artifacts/identity.lykn) is a preflight result.
The new owner proof must reject its final wrong-owner arm even with
a fallback. The [selection control](artifacts/selection.lykn) also checks
runtime selection after an opaque call. The [shared case](artifacts/shared.lykn)
tests two reads of the same frozen singleton via different paths. They
are the same object, so either escape expires both existing proofs. A
new read of the resolved frozen namespace may prove membership anew.
The earlier alias stays unproved. Only the final match should reject.
Other owners and other cases keep their separate identities.

§§10.2 and 10.7. Teach the frozen singleton, its spelling as a value, and a complete and incomplete local match. Show why a same-named case on a second owner cannot match. Update guide 05 and any earlier statement now superseded.

## Acceptance

Freeze the previous paired corpus and red controls before enforcement. Verify changes against it, including existing rejects, warnings and runnable cases. Check the re-extracted Book and guides, rendered HTML and EPUB, real supported routes, defensive throws and regressions from earlier slices. Record independent acceptance, remaining limits and handoff. Stop for an unsafe migration, a new policy question, or an unresolved serious issue.
