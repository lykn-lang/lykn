# Nested-match checkpoint

The compiler bases are the promoted `b6f4a512` and Book `08118b45`.
The local compiler branch is `codex/p03-a14-s02-nested-match`. This
checkpoint describes draft builds and keeps the slice open.

## Compiler behavior

The promoted replay produced 270 observations from 27 Lykn sources.
It covered two producer profiles and five routes. The retained Slice 01
corpus also passed all 287 oracles across 380 observations on the promoted
baseline.

The Slice 02 draft executed the complete nested example and diagnosed the
omitted inner case and the deliberately wrong typed use. Native check named
`Result:Ok -> Option:None`. The latest staged Public checkpoint also
diagnosed the wrong nested owner. Product and recursive controls passed,
including static rejection of the diagonal-only product and a missing
recursive case. Native check admitted the scoped explicit-return and tail
examples.

Independent review found a regression in the native draft: a literal-only
`Option:Some 0` row could stand in for every `Some`. Promoted check
rejects that source. The draft accepted it and threw at runtime for
`Some 1`. Literal constraints and guard proof changes remain under review.

The first nested browser draft measured 100,213 gzipped bytes. The draft
with corrected nested diagnostics measured 100,353 bytes. An intermediate
guard draft measured 100,415 bytes. All used `make bundle-size-check`,
Deno 2.7.7 and the frozen dependency lock, with 100,352 bytes as the cap.
The latter two measurements failed the gate.

## Book candidate

The private Book commit `3863e8c` adds the nested result lesson and the
failed-guard field reread to §§10.3, 10.4, 10.7, and 10.8, with a §5.5
link. Scoped native doctests passed 38 cases. Strict Public ran the
actual nested lesson and ordinary failed-guard fences. It rejected both
deliberate error fences. The new nested lesson follows the original flat
applied match lesson. HTML and EPUB built and the EPUB integrity check
passed. In-app browser navigation followed the §10.3 link to §10.8 and
showed the three outcomes and missing-inner-case path.

## Remaining checks

The two Luna 6/high compiler lanes and independent Sol 6.1/high CDC
retain their separate roles. A third Luna context handled the Book draft
while the Public compiler work continued. All authored replay logic uses
Lykn. No Python execution is permitted for the slice.

Finish guard effects and deduplicated coverage diagnostics, rerun the
retained and new corpora against a frozen compiler pair, and record the
actual pinned browser gate. The normal throwing-function guard control
remains in scope. The inherited direct throw guard emission defect is
tracked as [D-2612-GTHR](../../../../backlog/discoveries.md#d-2612-gthr--direct-throw-in-a-match-guard-emits-invalid-javascript).
