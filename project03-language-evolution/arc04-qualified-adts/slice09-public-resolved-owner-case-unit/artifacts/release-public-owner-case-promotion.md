# S09 release promotion

On 2026-12-14 the operator authorized promotion of accepted S09 after an
independent check of the release composition, followed by opening S10.

GitHub had advanced from `7fb021a3` to `115eb9a4` with its accepted
native guard-aware match fix. The local release fast-forwarded to that
revision. A dedicated promotion branch replayed the four accepted S09
patches from `b6903e12` on top. Git range-diff reported all four patch
pairs equal. The sole effective difference from the previously accepted
task tip is the already published change in
`crates/lykn-lang/src/analysis/match_check.rs`.

The local release then fast-forwarded to
`7a5db68775731931c081119860bc5557715a4cdc`, tree
`3533955391cfd259c95e7c7e3f5613b960f708fa`. Sol 6.1 High validated
that exact clean release checkout independently. Standard-workspace
`make check` passed with 1,730 JS/Lykn tests and 485 documentation tests.
Focused public and scoped-let checks passed 37 cases. Focused native
match checks passed 19 cases, including all three new guard-aware
checks. Cold copied-CLI M6 recorded 103 passing materialized tests,
six steps and 20 mirror comparisons. The first canonical attempt
stopped at the Lykn syntax gate on a sandbox file-read denial.
The authorized retry of the same command passed.

GitHub `release/0.6.x` fast-forwarded from `115eb9a4` to `7a5db687`.
Direct readback confirmed that tip. The published S09 task branch
retains its original accepted `b6903e12` tip. All six hosted release CI
jobs passed, including the DD-37 bundle size gate, documentation,
publishing pipeline, and the Rust, JS and Lykn suites.
[Published release commit](https://github.com/lykn-lang/lykn/commit/7a5db68775731931c081119860bc5557715a4cdc) · [Hosted CI](https://github.com/lykn-lang/lykn/actions/runs/49385596363)

The [independent release replay](release-public-owner-case-promotion-replay.tar.gz)
preserves the exact ancestry, gate outputs, and release build and
materialization receipts. Its SHA-256 is
`16c954d33ac215c23580ea7c2fbc622d241b35b3c7d71aeb6d66f943d41575dd`.
[S10](../../slice10-typed-boundary-prerequisites/slice-plan.md) opens
from this verified composition.
