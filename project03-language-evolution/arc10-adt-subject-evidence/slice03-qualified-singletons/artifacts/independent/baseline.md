# S03 independent preflight

2026-12-20. Governing opening a0ac2077; S02 close30d73653. Baseline compiler
c63d5f8bbccd21be502a674738a712ef936c2a0b and Book2070462cf7d5d9321889fc7aa6af8a7667883bd2.
The warm independent S02 candidate/book clones and own caches are reused as
authorized. New authored evidence lives only under s03/cdc. No S03 candidate
has been accepted.

The predecessor real corpus has430 sources and978 extracted inputs. Arbiter
entry/changes.json is empty. Four direct-member sites were independently read:
type_test.lykn's complete Option:None match and the ADT semantic fixture's
Option:None nested-pattern fallback and two ZeroForms fallback matches. These
are complete/defensive forms rather than prospective missing-case migrations.
The arbiter owns the full prospective population and package gates.

Actual native baseline checks of both source units pass. Draft2 checks also
pass, and complete stdout/stderr transcripts compare byte-for-byte. The old
zero-argument call is rejected at2:13 as a value that cannot be called. Logs
are target/before-{type-test,adt-fixture,zero-call}.log and draft2 counterparts.

replay-singletons.lykn defines61 independent native/Public controls. All pass
on the actual repaired baseline through check, both emissions and runtime.
The table covers direct, named, alias, grouped, scoped-let and namespace-alias
flows in initializer/call/function-return positions; full family vs omitted
fielded sibling; wrong-owner, copied, function-reference, namespace, legacy and
shadow negatives; guards, both zero-case declaration spellings, frozen identity,
captures, and argument order. No fake compiler or external behavior model.
The last two controls cover immediate qualified-read escape and its distinct
argument-evaluation boundary; the per-argument premature barrier was flagged
to CC before the candidate build and corrected there.
The c63d5f8b prospective red has exactly84 native assertion failures across28
intended diagnostics. The retained65-case S02 primary baseline passes with its
old enforced decisions and only the new singleton row pending.

The arbiter settled the singleton-specific effect rule before implementation:
existing references to the same zero-field CaseRef represent one instance and
expire together, including separate namespace-alias reads. A later direct
resolved namespace read may establish fresh evidence; old aliases stay expired.
Escaping an expired old alias expires fresh evidence for that same CaseRef.
Different owners and distinct singleton siblings stay independent. These exact
oracles are encoded, rather than treating each read as a fresh object.

The S02 regression sources are retained separately. Only singleton-origin's
prospective Toggle expectation changes; all fielded, capture, ordering and
legacy oracles remain as accepted in S02. Their before phase uses c63d5f8b's
existing S02 enforcement, not the obsolete pre-S02 outcomes. Repair and boundary
helpers retain S02 expectations throughout.

Book CC was warned that a proved wrong-owner singleton row must reject even
with a fallback; a runnable defensive runtime contrast needs an explicitly
unproved source. D-2612-MIXZ remains separate from this no-layout-change slice.

Baseline commands use the real own c63d5f8b CLI, Deno2.9.6 and real repaired
Public package. Caches remain under the own S02 root. JSON reports retain
actual native argv, exits, stdout/stderr and outputs. Final review/build and
paired Book reproduction remain pending.

## Provisional draft2 reproduction

Copied real binary SHA2562d0d10f3ab77951734dba50f766e440cd14d4ef8e7d17fc9294bfbbfc4b6e144.
All61 singleton,65 retained-primary,18 boundary and23 repair controls pass
with zero failed assertions. This is quick copied-binary feedback, not a
frozen-source independent-build acceptance. Both CC and arbiter received the
exact result. Final guide/tests/commit and paired Book pins are still needed.

Book draft review requested three changes, now incorporated: move identity
inspection calls after the matches so they do not expire the claimed subject
proof; put the omitted sibling in expression position to demonstrate the new
rule rather than old root compatibility; and name lykn(source)'s current limit
without internal slice jargon. Final examples and render remain to reproduce.
