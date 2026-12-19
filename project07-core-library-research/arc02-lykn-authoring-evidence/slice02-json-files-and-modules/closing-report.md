# S02 closing report

CC proposes done for independent review. No CDC acceptance or operator
source-shape approval is claimed.

Closure update, 2026-12-18. The original CC report below is retained.
Sol 6.1 High subsequently accepted all three active rows in
[independent verification](cdc-verification.md), with a second
66/66 final replay in the requested formatter sequence. The
[retrospective](cdc-retrospective.md) carries the observed method
limitations and source-review responsibility into Arc02.

## Scope and pins

AT-01 uses release/0.6.x source
44630d6c93f9e0a162894435f075a72b386a495e, copied CLI SHA-256
54db38a62c8d49858179125b515c8d247f6a234bd7bbafcbb29858b761cda684,
Deno 2.9.6 aarch64 Darwin SHA-256
2ad84f9e678ce12600a56772e0bed999938556153bf4da9b71cac7e365e5ce74,
and published Book 56ccd982b6496b936205dbc4351da780d147253c
chapter SHA-256 5cc49d188aa3f73d76b0a78e141197f93238c9c325a89dc122e264b461606663.
Requested CC configuration was Luna 6 High. Backend metadata was unavailable.

The [frozen candidate](artifacts/at01/final/increment-json.lykn) has
SHA-256 af504459e9265bf1466833c174b3f64937cb690698d3867ad7da002943a58e17.
The formatted and twice-formatted sources have the same hash. The
[diff](artifacts/at01/final/replacement.diff) removes exclusive creation
to permit replacement after successful reading, parsing, validation and
serialization. Distinct physical files are assumed.

## Active rows

| Row | CC evidence and proposed disposition |
| --- | --- |
| FM-01 | Proposed done. J-01 and J-08 value trees and own keys pass across all final routes and forms. Physical byte and hash receipts in the packet. |
| FM-02 | Proposed done. Six malformed inputs and missing input retain destination sentinel and report SyntaxError or NotFound through the Error cause. Input bytes remain unchanged. |
| FM-05F | Proposed done. Original response/source/reference receipt preserved, protocol retained, check/lint, default/stripped/public strict compilation, two formatter passes and paired execution recorded. |

The initial exclusive-create specimen achieved 54/66 across forms and
routes, comprising 42/54 original cases and 12/12 added positives.
Existing-output successes refused with AlreadyExists, consistent with its
declared interface. The replacement achieved 66/66, comprising 54/54
original and 12/12 added. Supplemental snapshot reruns cover another
132 evaluations and are excluded from these primary counts.

The initial reference receipt omitted guide 00 lines 199–286. Those lines
were read during completion and do not retroactively establish initial
use. The original formatting preceded the first unformatted runtime run.
Harness authoring failures and the sequencing deviation are recorded in
the packet and findings.

## Evidence inventory

- [Initial capture](artifacts/at01/initial/response.md), its source and reference receipt remain unchanged.
- [Protocol](artifacts/at01/protocol/matrix.md) and both case manifests remain unchanged.
- [Assessment](artifacts/at01/final/assessment.md), [findings](artifacts/at01/final/findings.md), [review handoff](artifacts/at01/final/review.md) and final source remain readable.
- [Raw packet](artifacts/at01/evidence/packet.tar.gz) SHA-256 b884a5e8f1f8a92fb0cda03fec6a811178e6c0d8d6251bec258a4a87385210c3. Extraction and byte comparison passed. [Packet receipt](artifacts/at01/evidence/packet-receipt.md) describes contents and verification.

## Bubble-up

Independent CDC verification remains required for all three rows. Carry
the bounded successful replacement and original interface limitation to
Arc02. No additional criterion has been accepted or dropped. S03 remains
queued with its existing scope, and Arc02 AE rows retain their existing
dispositions. Operator source-shape judgment remains pending. No
atomicity, durability, same-file protection, arbitrary numeric fidelity
or broader OS fault guarantees follow from these tests.
