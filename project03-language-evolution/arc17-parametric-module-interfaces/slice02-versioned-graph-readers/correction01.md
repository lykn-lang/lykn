# Correction 01 · native wire parity

Withhold approval of `f78b5a21`. The initial [integration](integration.md)
and the 53 shared text cases passed. An independent source comparison
suggested four additional controls. The isolated native test grouped all
four failures into one test. Public rejected all four.

| Input | Problem |
| --- | --- |
| `bad name` | Two words cannot occupy one parameter position |
| `T[]` | Brackets are not eligible binder characters |
| `__lykn_adt_v2_case_NotPresent` as owner token | The reserved name advertises a case |
| `__lykn_adt_v3_owner_Pair` for a v2 owner | The reserved prefix advertises an incompatible ABI |

Repair native binder checks in owner and callable tables. Compare
generated role and exact ABI digits on decoded physical owner and case
names. Preserve explicit non-generated names and the validated v1 lift.
Retain the red tests, positive controls and all independent cases. This
is one correction to the private Rust reader. No compiler activation,
profile selection, browser entry change or package release.

[Original CDC archive](artifacts/cdc-1.tar.gz), SHA-256
`c75679ac79267581553b9a2a1d5844ca279dd9f9b7e5ca2102b1ba72f2e81c84`.
The two native test groups reproduced the errors before correction.
Retain their red and green logs. Source manifest 2 was invalidated
during preparation. Only manifest 3 is eligible for acceptance.
Its SHA-256 is
`5a817f9d68b9d25182ecdd3e4349261ace67165bd0f6da32f261cb5be1b8b85e`.
The corrected Rust source hash is
`7ab1fe94c9dc3e7183caa551f7b5f7bb368330a7084d59e4e1c6bb4ac47933ea`.
