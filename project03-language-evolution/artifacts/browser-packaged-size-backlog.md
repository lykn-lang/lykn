# Backlog · packaged Lykn compiler size

**Queued on 2026-12-21.** Use an interim 96 KiB browser gzip cap to
make room for L2. L1 measured 92,144 bytes under the previous 92,160-byte
cap. See the [retained dependency audit](../arc12-lexical-type-parameters/artifacts/browser-size-audit-and-plan.md).
Measure the complete bundle at [the first L2 checkpoint](../arc13-local-parametric-construction/slice01-local-construction/slice-plan.md).

**Updated 2026-12-21.** L3 Slice 01 measured 99,803 gzip bytes with the
pinned recipe. The Operator approved a temporary 98 KiB cap (100,352
bytes), and the [close rerun](../arc14-applied-adt-matching/slice01-local-qualified-arms/artifacts/browser-size-close.md)
passed with 549 bytes of headroom.

**Updated for Slice 02 on 2026-12-21.** The Operator approved a temporary
108 KiB cap (110,592 bytes). The [independent pinned rerun](../arc14-applied-adt-matching/slice02-nested-evidence-guards/artifacts/browser-size-close.md)
measured 100,530 gzip bytes and left 10,062 bytes of headroom. Use this
measurement for the queued investigation into a longer-term cap.

First, test one static boundary for the private inspection methods
that esbuild retains in the browser. Keep the live graph and identity
probes. If that is insufficient, re-audit shared nominal and export
planning and the packaged compiler's real entry points. Compare the
same full browser payload with locked tools, including real HTTP and
DOM controls for any packaging change. Preserve Deno and embedded
consumers. Track downstream generated-code size separately.

Recover a workable margin, then bring the measured numbers back
for a cap decision. Previous request-settlement and nominal-check
sharing attempts increased gzip size. Keep the shadowing witnesses
and the original measurement recipe in any new investigation.
