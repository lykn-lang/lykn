# LC-02 · Local owner selection

[Ledger](ledger.md) · [Contract and API impact](artifacts/local-contract.md) · [Independent verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md) · [GC-02](../../../project21-functional-composition/arc02-generalised-composition/slice02-three-family-selection/closing-report.md)

## Disposition

Accepted locally on codex/p21-a02-composition at `9bfb6d09`
from d0ef1e3d. The exact type-local clause is `:implements ((>>= and-then))`.
Required constructor syntax remains intact. Resolve the named function
as a checked local generic declaration and identify the single changing
owner parameter from the signature. The derived operator captures both
stages once and retains the selected implementation through shadowing.
No runtime provider or lookup table is needed.

The [author review](artifacts/owner-review.md) and Duncan's approval
cover the mapping and inference choice. Lead and CDC checked the actual
diagnostics and the emitted calls. This local disposition excludes
imported owner metadata, publishing, release integration and final human
review. Preserve the teaching work in LC-04 and GC-04.

## Verification and corrections

The frozen 22-path candidate matches tree
`0ea39080f031f26bccb021db0875ec125802d3d4`.
The lead ran make check with incremental compilation and debug
information disabled for the dev and test profiles. All 2,497 Rust
tests in 71 groups, 2,021 JavaScript and Lykn tests with 121 steps,
and 503 documentation tests passed. The committed cited-path check
passed for 66 documents. Rust formatting, whitespace, tracked path
scope and the refreshed embedded mirror passed. The JavaScript build
trees matched source apart from omitted package metadata. Independent
replay used the same release binary with SHA-256
`98784a75350a2ac931c0b3088e56aec88ef3ec8d7e37d89d19ec11766de26590`.
CDC reported 29 of 29 native checks and 116 of 116 route outcomes,
comprising 44 executions and 72 refusals.

The pinned Deno 2.7.7 bundle gate measured 121,048 gzip bytes,
3,125 above the d0ef1e3d measurement and 1,832 below 122,880.
The existing astring condition warning remains in the build log.
Runtime replay used Deno 2.9.6. The lead extracted the packet and
replayed the captured observations and a fresh run of all 184
outcomes. Emitted files matched. Two stability observations changed
the order of identical unused-binding warnings. Research helpers also
emitted unused-binding warnings. No warning-free replay is claimed.

The [three correction assignments](slice-plan.md#correction-record)
used three of five passes. Two remain unused. Keep the original failed
gates alongside the green checks.

1. The first candidate grew the syntax representation and failed
   warnings-denied lint. Compact nonzero occurrence identities removed
   the lint with no suppression. Four Public and browser cases needed
   corrections to shadowing, generic aliases and multi-expression stages.
2. The CLI, classifier and Public suite each detected an old constructor
   clause diagnostic regression. Restore the specific diagnostic and
   positions. The original tests remain. The first CLI rerun selected
   zero tests on the library target. The binary target ran the test.
3. A supplemental delayed use of a result after a second effectful
   call failed on Public and browser. The final rule tracks checked
   composition separately from purity. The ordinary invalidator still
   runs. Only a complete local owner with scalar fields qualifies for
   the bounded restoration. No general effect inference is claimed.

[CC and CDC materials](artifacts/implementation-and-review.tar.gz)
include both implementation lanes, targeted checks, failures, source
snapshots and independent replay. SHA-256 `fc01722bde67914c3536d7860b4a631ed9e06c3f2f7a7d5c2a557bc9c18b2fa3`.
See GC-02 for the [integrated evidence](../../../project21-functional-composition/arc02-generalised-composition/slice02-three-family-selection/closing-report.md)
including the full gate logs. The two matrices overlap in subject matter.
Keep their denominators separate.
