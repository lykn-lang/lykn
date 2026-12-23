# LI-01 accepted privately · December 22, 2026

The private pair `3f20af81` and Book `4f85bf6` meets the v1 imported
owner assignment. CLI and Public compilers recognize qualified imports,
including a renamed binding through a forwarding module. The CLI checks
actual local producers without executing them. TypeScript consumers can
use the public owner without gaining its private types or internal keys.

[Independent Sol 6.1 High CDC](cdc-verification.md) passed 223 validation
observations, 66 runtime checks, four private producer comparisons and
five strict TypeScript files. The [CDC archive](artifacts/cdc.tar.gz)
includes reproduction instructions, pins and original attempts.
SHA-256 `c5d88c792f2fd8f3fb23841782d8d904a1bd3f6cda595fec22b7d1f58bafbed9`.
See the [coordinator receipts](integration.md) for complete gates.
The [first candidate](review-candidate.md) required
[route and identity](correction01.md) and [declaration](correction02.md)
corrections. Both corrections passed independent replay.

Retain the [documented limits](cdc-retrospective.md) and
[M1 handoff](handoff.md). This is local acceptance. Release, Book
publication, LI-02 through LI-06, version 2, package selection, helper
trust and propagation require their own gates.
