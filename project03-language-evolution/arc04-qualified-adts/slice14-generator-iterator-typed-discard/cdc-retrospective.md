# CDC retrospective for generator typed discard

Sol 6.1 High independently verified the bounded change at
`2872d6a5`. The assessment covers the issued prompt, retained
contributor attempts, the independent test runs and the separate
reproduction on the published compiler. The full CDC assessment
and receipts are in the [delivery record and replay](artifacts/generator-iterator-typed-discard-delivery.md).

The source reused existing iterator setup and generator machinery.
The independent nominal witness held a valid outer decoy and swapped
the selected object during the iterator call. This made accidental
name lookup observable and established that the generator checks the
original object in formal order. The test also exercised both async
cancellation forms and distinguished an explicit `:any _` read from
a bare elision.

Two authoring corrections changed the evidence. The initial native
implementation restored a private marker as a textual binding and
emitted invalid JavaScript. Carrying the exact compiler identity
through setup fixed it. An earlier negative test still expected the
newly admitted generator signature to stay on the old path. Updating
that assertion brought the cold suite into agreement with the
accepted contract, with neighboring exclusions still covered. Future
prompts for a newly admitted form should identify the exact prior
negative assertion that is expected to change.

The first independent witness uncovered a native await grouping
defect. The original Source, generated output and failing runtime
are in the replay. The reviewer moved the witness's await into the
selected branches and kept the original expected values. The
published compiler reproduced the defect in a simpler program even
with a successful exit, so the
[backlog](../../BACKLOG.md#native-await-of-a-conditional--2026-12-17)
retains the case and its value-level discriminator.

The independent run kept the actual 27-fixture cold inventory, 20
materialization comparisons, and 94 explicit module evaluations.
The cache inventory records the compiler inputs observed during
replay. The review followed separate implementation and validation
leases. It proposes no broader workflow change.
