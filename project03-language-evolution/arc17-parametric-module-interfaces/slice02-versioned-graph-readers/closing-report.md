# Internal reader acceptance · December 23, 2026

Private `9829360de39425439eb83a3ad31b2cc0426c8e75` passes GR-01
through GR-04. Native and Public can read exact v1 and v2 descriptions,
preserve per-owner ABI and instantiate declaration-scoped parameters.
The compilers continue to reject v2 inputs through ordinary compilation.
No released compiler or Book changed in this slice.

The first [candidate](review-candidate.md) passed [local integration](integration.md)
but failed four additional [independent controls](correction01.md).
The [corrected replay](cdc-verification.md) passed. The final staging
matched the original CLI and classic bundle byte for byte. The default
browser measured 114,091 gzip bytes, 597 below the hard ceiling.
The Operator chose [opt-in module compilation](browser-entry.md).

Final checks passed 122 top-level, 297 CLI and 1,463 library unit
tests plus integration tests, 1,928 JS and Lykn tests with 121 steps,
499 docs tests, the local publishing pipeline and six Book fences.
Build and dist each reproduced the 53 original and four additional
text verdicts. All 14 product and seven source checks passed.

[Correction receipts](artifacts/correction01.tar.gz) include the
focused failures and final passes, interrupted stage and complete
rerun. SHA-256 `3df41e334c3df5ff9464e87c00b9a5c56e526e6e1323a9cc569a3e169944364e`. Use the [initial archive](integration.md)
for shared inputs. Extract the correction receipts at the parent
of its `lead` directory. The separate [CDC archive](cdc-verification.md)
holds the fixture directory for the cohort and supplement probes.

[S03](../slice03-producer-verification/slice-plan.md) starts with
[observations from four builds](../slice03-producer-verification/entry.md).
Its evidence must bind actual source and emitted bytes before a
consumer can rely on an interface. Keep S04 consumer integration,
Project11 reception, helper proof and managed compatibility open.
