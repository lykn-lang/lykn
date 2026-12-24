# Arc05 integration · 2026-12-23

Duncan authorized promotion of [the accepted correction pair](closing-report.md)
followed by Project11 Arc06 S01 only after both exact GitHub runs pass.
Autonomous Mode, OpenAI Luna 6 High CC and independent OpenAI Sol
6.1 High CDC. The coordinator handles Git, full gates, hosted verification,
evidence and ledger integration. CC verifies the Book build and renders.
CDC independently inspects both corrections and exercises the compiler.
No contributor Git writes. Keep research tooling in Lykn. No Python,
Ruby, Fennel, Node, npm tooling additions or handwritten JS helpers.

The fetch found clean release/0.6.x at 438fdc2a and Book main at d805d824
matching GitHub. The three and one task commits respectively fast-forwarded
without rebase to c69dbae3 and 34fc767. Use lang/.worktrees/0.6.x,
Book main and ignored target/promote-pg07/{cc,cdc,lead,live}.
Planning stays separate in lang/.worktrees/planning. Ordinary pushes
trigger compiler CI, Book Pages deployment and rolling EPUB refresh.
No package publication, new release tag, planning push or extension to
S02. Operator gates remain with Duncan.

## Local verification and pushes

The integrated release executable matched the accepted one at
`4844f9c6ea9ffc0eae6a8dfed6263f999b2522017eda35e4c2a2fe9169e5a061`.
Full make check passed 66 cited documents, Rust groups of 123, 300
and 1,486 plus integrations, 1,967 combined tests with 121 steps and
501 documentation tests. Publishing checks and dist passed. The
pinned Deno 2.7.7 comparison returned 114,627 gzip bytes, 61 bytes
under the unchanged gate.

The previous companion directory was preserved. The fresh release run
`d8f0d477-b2f8-4b19-9a64-a25e876a2ac4` rebuilt fs and named-options.
Their macro bundle and helper JS matched the private build. All 16
file cases, the standalone fs example, 34 single-file examples and
six staged module sources passed. The local, JSON receipt, renamed
and forwarded cases printed `42 g`, `foreign`, `paid` and `paid 0`.

Book tooling passed all 15 tests, HTML and EPUB builds and ZIP checks.
All 544 runnable fences passed. One qualification to CC's report is
important. Both links added here point to chapter pages. The older
`#a-verified-helper` destination exists only in HTML. In both old
and new packaged EPUBs the corresponding heading lacks its ID. See
lead/heading-comparison.log and D-2612-EPID in the
[register](../../backlog/discoveries.md).

CDC verified five embedded mirrors, 378 observations with no differences,
20 extra output and warning checks, eight fresh statement compile/runtime
pairs and 36 focused tests. The reviewer accepted both pushes. Immediately
before pushing, another fetch found no intervening changes. Neither
branch added merge commits. Ordinary GitHub pushes and exact remote
head comparisons passed.

## Hosted disposition

[Compiler CI](https://github.com/lykn-lang/lykn/actions/runs/51481235796)
passed six jobs for `c69dbae38678bd0ebf096cb9f0315c5c1e65827d`.
[Book build and deploy](https://github.com/cnbbooks/lykn/actions/runs/51481241135)
passed for `34fc767034f0a59c1bb36cd5b9d4f414e4444c8a`.
The live chapters 10, 14 and 16 and the downloaded rolling EPUB
contain the new example and links. Asset 931561125 passed ZIP integrity
and matched GitHub's SHA-256
`730fc5e31d7865c4f8a0f0ad03a7194c28f9a90bbd36deb591c4ec3b61c3b2d6`.
The published heading still lacks the fragment ID.

[Promotion evidence](artifacts/promotion.tar.gz) · SHA-256
`1b83284af8f725bcf92b5ed7b5afefbc9dca484d8a719010211e2a40ed35f1cc`.
Extracted replay reproduced 378 observations, zero mismatches.
This completes AD-08 integration and opens [Arc06 S01](../arc06-option-result-and-propagation/slice01-local-result-design/slice-plan.md).
