# S02 stored function signatures

[Assignment](slice-plan.md) · [Ledger](ledger.md) · [Earlier CDC hold](cdc-verification.md) · [Retrospective](retrospective.md)

The accepted compiler on `codex/p21-a01-callbacks` is 72d9a31c.
The [S02e review](../slice02e-module-stored-calls/cdc-verification.md)
and [lead replay](../artifacts/s02e-composition.md) resolve the module
expression blocker in the original review. GitHub release/0.6.x and
Book main already carry the [lesson](../artifacts/release-48c6660e.md).
This last compiler change is local.

## Acceptance walk

| Row | Disposition and evidence |
| --- | --- |
| ST-01 | Met. [LS-06](../artifacts/ls06-composition.md) covers the standalone and generic-neighbour bindings, immutable literal capture, aliases and changed result type. The final compiler runs the same lesson and reproduces the historical controls. |
| ST-02 | Met. [Module calls](../slice02e-module-stored-calls/closing-report.md) close the 24 original misses. Checked and stripped native and both JS routes reject the invalid calls at compile time. Existing output, arity, erasure, unsafe narrowing and factory negatives remain in the replay. |
| ST-03 | Met. [Native pattern controls](../artifacts/s02b-native-lexical.md), scoped aliases and both positive and negative match payload cases retain lexical identity. A finite literal gives evidence that an arbitrary number cannot supply. The quoted initializer is excluded from use checking. Its runtime failure is a separate open discovery. |
| ST-04 | Met. All [six local and ordinary-result cases](../artifacts/ls05-composition.md) retain their disposition. No precise signature is recovered from an unknown result. |
| ST-05 | Met. The 26 retained families include the broad callable, generic specialization, identity, C1/C2 and S01 controls. The [four reviewed changes](../artifacts/s02e-review.md) concern a single quoted program. |
| ST-06 | Met. See the [current full, citation, lesson and size checks](../artifacts/s02e-composition.md), [published lesson](../artifacts/release-48c6660e.md) and [original size-policy decision](../artifacts/ls04-amended.md). The temporary 120 KiB cap still needs review at arc close or before any increase. |

## Handoff

RF-02 and RF-02e close for the task branch. D-2612-FSIG and D-2612-MCAL
are resolved within this scope. The [discovery register](../../../backlog/discoveries.md)
retains explicit widening to bare `:function` (EXBR), grouped scalar
evidence (GRPF), explicit quote runtime semantics (QVAL) and standalone
Book tooling (BK29). No new syntax, published package or wire format.

FP-02 remains open for returned functions. RF-03 should compare a
function that always adds two with a factory that captures an arbitrary
number. Check generic capture, fixed specialization, wrong inputs and
outputs, mutation, scope and stripped execution independently. Preserve
the broad-return control. The next integration, opening S03 and Duncan's
review of the arc remain separate.
