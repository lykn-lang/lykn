# Independent review of the internal readers

The separate Sol 6.1 High reviewer froze a graph containing real
differences in module identity, definition kind, ABI, lexical scope
and argument order before testing. The reviewer inspected and ran an
isolated copy of the Rust implementation through a test-only attachment.
The attachment did not change product visibility. The JS probe was
authored in Lykn and compiled against isolated inputs.

[Candidate 1](review-candidate.md) required [four corrections in one
pass](correction01.md). The reviewer reconciled the original isolated
files with the committed candidate after the working file changed.
The final seven source pins match before and after replay. The corrected
copy matched the live native sources before the test attachment.

| Row | Independent observations on `9829360d` |
| --- | --- |
| GR-01 | Exact v1 lift, local control, old-reader rejection, malformed versions, duplicate keys and record positions. Version getter was never invoked |
| GR-02 | Alias and defining installation resolution, role and ABI agreement, mutable and frozen profiles, grounded forwarding and private references |
| GR-03 | Seven instantiation checks including declaration-scoped parameters, callable and owner namespaces, simultaneous substitution, arity and scope failures. Both invalid binder spellings rejected. Maximum safe binder accepted |
| GR-04 | All four Rust test groups passed. Public gave 123 expected results across 118 initial and five supplemental observations. Shared 53 text cases agree. Four supplemental native counterexamples now reject. Coordinator owns the separate full gates |

An exact reader proves syntactic and semantic consistency of the supplied
description. It cannot establish producer provenance, actual exported
bytes or helper guarantees. Carry diagnostic context and real build
controls into the [next assignment](../slice03-producer-verification/slice-plan.md).
See [review lessons](cdc-retrospective.md).

The reviewer's [combined replay archive](artifacts/cdc-3.tar.gz)
has SHA-256
`5594ba9b0d318be84630884da4f3fa32c7e93f4370de75391c88a629c70628cc`.
It includes both candidate histories, the verdict, frozen fixtures,
Lykn probes and isolated native test attachment. The independent
disposition accepts the pure readers and instantiation. GR-04 also
requires the coordinator's final staging and suite receipts.
