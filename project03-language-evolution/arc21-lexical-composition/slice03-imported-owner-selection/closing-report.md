# LC-03 · Imported owner selection

[Ledger](ledger.md) · [Contract](artifacts/module-contract.md) · [Independent verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md) · [GC-03](../../../project21-functional-composition/arc02-generalised-composition/slice03-imported-composition/closing-report.md)

Verified locally at `87359a591d72bade70838067f93ed3122d4316d3` on
codex/p21-a02-composition, direct child of [release 9bfb6d09](../release-9bfb6d09.md).
The 17 reviewed paths match tree
`fec3ff608d415d51f87be325b99d541f86d233bd`. Release integration of
this new commit is a separate decision.

## Result

The native and opt-in Public module paths use checked source to
associate the defining owner with the implementation. Both require
explicit ordinary imports of the type and selected callable. Renames
and named forwarding preserve their identity. Private proof stays
out of the wire and the runtime. The selected call uses the existing
ordinary function. A second implementation of the same type with
the same signature cannot replace it by assuming its name.

## Verification

The second full make check passed 2,503 Rust tests across 71 groups,
2,030 JavaScript and Lykn tests with 121 steps, and 503 documentation
tests. The existing producer rejection test passed unchanged.
Committed cited paths passed across 66 documents. Formatting, whitespace,
mirror and path checks passed. The pinned Deno 2.7.7 bundle measured
121,410 gzip bytes, 362 above the predecessor and 1,470 below the
122,880-byte cap. The existing bundle warning about astring and the
research helper warnings remain visible.

A test-only insertion arrived during the first optimized compilation
of the second full gate. The [lead packet](../../../project21-functional-composition/arc02-generalised-composition/slice03-imported-composition/artifacts/modules.tar.gz)
contains witness.txt and witness-hashes.log. Removing that test block
from the comparison copy reproduced the previous file hash exactly.
The normal artifact refresh rebuilt the optimized compiler with the
same binary hash. All tests ran after the addition. The final manifest
is scope-final.sha256. The gate and replay used the same release binary
`36f67521d898ecc3e1d17f836e87a6146263d100ceee93851f7540ca47b2a1f3`.

## Corrections and retained limits

Two of five correction passes were used. [Correction 01](cc-prompt-iteration02.md)
restored disconnected-module rejection and repaired the overlapping
source fixture. [Correction 02](cc-prompt-iteration03.md) restored
the declaration diagnostic and specialised a generic first stage from
a proven concrete second stage. The original missing-field declaration
comparison in the CDC Public harness is invalid. Its replacement verifies
actual JavaScript and interface data. Native checks use real declaration
files. The first gate failed before documentation checks. Preserve
that result and the earlier authoring failures.

[Implementation and review evidence](artifacts/implementation-and-review.tar.gz)
has SHA-256
`6532d0875d4f5cbdcee6b412f79668ca788814cfa18b0e49c0e724f604c2acc6`.
The CC handoffs are under p21-cc and the independent records under
p21-cdc/modules. The [consumer replay](../../../project21-functional-composition/arc02-generalised-composition/slice03-imported-composition/artifacts/replay.md)
identifies the separate lead evidence and limits. Existing separately
verified helper restrictions remain. Preserve the native typed-let
and export-before-match cases for further review. LC-04 owns API
review, cost, guides, runnable examples and release handoff. No package
or Book publication follows from this acceptance.
