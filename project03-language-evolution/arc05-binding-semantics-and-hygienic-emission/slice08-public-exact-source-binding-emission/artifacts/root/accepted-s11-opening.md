# S08 opening comparison at accepted S11

Public package bytes came from the independent Git archive of
`83050baf`, the accepted S11 source. The read-only replay used the
earlier [baseline](../../../artifacts/s08-readiness.md) fixtures and the
Lykn-generated runner retained by S11. The probe and every emitted
module completed with exit 0. See the [runtime receipts](accepted-s11-opening.tar.gz).

| Fixture | Public opening result | S07 native |
| --- | --- | --- |
| Outer exact read | `2` | `1` |
| Free name and local | `1 1` | `41 1` |
| Escaped declaration | `2` | `1` |
| Forward helper | `41` | `41` |
| Catch rest alias | `8 8` | `100 8` |
| Catch rest default | `41 41` | `100 41` |
| Catch rest shorthand | `8 8` | `100 8` |

S11 has restored grammar admission for all three rest operands. Their
remaining capture belongs to S08's exact local occurrence resolution.
The initial S08 internal checkpoint uses this comparison as a behavior
boundary. Final Source activation must produce the native outcomes.
