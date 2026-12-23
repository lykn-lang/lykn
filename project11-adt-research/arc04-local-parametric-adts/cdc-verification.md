# Arc04 receiving review · December 22, 2026

**Final disposition** · [Independent review](artifacts/acceptance/independent/README.md)
accepts PA-01–07 on `7afe1df8` and Book `9c769baf`. The corrected build
and dist passed 180/180 each. Classic passed 36/36 and all 96 generated
pairs matched. [Frozen gate](artifacts/acceptance/candidate.md) passed.

The [promoted replay](artifacts/acceptance/README.md) and independent
[Sol 6.1 High checks](artifacts/acceptance/independent/README.md) held
acceptance at `64b8b2e8`. Public and browser failed on an unused pair of
owners sharing a case. The classic compiler reproduced it. One lowering
defect accounts for the failures across stages. Keep those observations
separate from any later correction.

## Evidence by candidate delivery slice

| Slice | Review |
| --- | --- |
| S01 · PA-01 | [Lexical declaration evidence](../../project03-language-evolution/arc12-lexical-type-parameters/cdc-verification.md) covers binder scope, arity, malformed input and compatibility. [CC replay](artifacts/acceptance/cc/report.md) distinguishes aged L1 oracles from invalid current module output. The second definition cannot introduce a second flat function. |
| S02 · PA-02/05 | [L2 review](../../project03-language-evolution/arc13-local-parametric-construction/cdc-verification.md) and the 24+10 fresh cases compare known conflicts, missing information, partial cases, typed repairs, joins and singleton use. Checked and stripped compilation both retain static decisions. Strict Public and browser are checked routes. Non-strict is an unsupported-use control. |
| S03 · PA-03/06 | [Applied matches](../../project03-language-evolution/arc14-applied-adt-matching/closing-report.md) and the independent consumer cover selected fields in sequences, guards, missing paths, wrong owners, invariant aliasing, foreign writes and rebuilding a new instance. An authentic outer token can survive a payload write. The test must reject stale **applied** evidence and separately observe current data through an open read. |
| S04 · PA-04/07 | [Promoted composition](../../project03-language-evolution/arc14-applied-adt-matching/artifacts/promotion-receipt.md), [local identity](artifacts/acceptance/identity-audit.lykn), [package controls](../../project03-language-evolution/arc14-applied-adt-matching/slice03-producer-boundaries/artifacts/composition/abi/README.md), [Book](../../project03-language-evolution/arc14-applied-adt-matching/artifacts/acceptance/publication.md) and the current compiler gate must compose. Generic package metadata and trusted imports are held for Arc05. |

## Limits that matter for consumers

A detached primitive read with unknown current type can still reach an
ordinary dynamic call. In the independent mutation control a checked
number boundary throws and a stripped call can concatenate the changed
string and 1. Native can reject earlier for a selected frozen wrapper.
The [established boundary](../../project03-language-evolution/arc14-applied-adt-matching/slice03-producer-boundaries/artifacts/ordinary-alias/independent/verification.md)
distinguishes that behavior from passing a stale applied instance as
proved. Capturing a field once, validating it and building a fresh typed
value is the portable repair. Freezing a case leaves its child mutable.

The [historical regression record](../../project03-language-evolution/arc14-applied-adt-matching/slice03-producer-boundaries/artifacts/closure/README.md)
retains the 28 behavioral replacements and surviving controls. Exact
identity of the lost 31-source set remains unknown. No broader guarantee
about every primitive expression, free JS name, package interface, source
position or browser environment follows from these results.
