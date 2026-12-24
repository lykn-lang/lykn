# Arc20 integration · 2026-12-23

Duncan authorized release/0.6.x and Book main promotion of the
[accepted private pair](closing-report.md) with a new fetch, validation,
ordinary pushes and exact-commit CI. Begin the remaining Project11
Arc05 acceptance work after both are green. No package publication,
versioned release or planning push.

The initial GitHub fetch agreed with local compiler `9640eba2` and
Book `4befccc`. The task branches were three commits and one commit
ahead with no divergence. Clean status and whitespace checks preceded
fast-forward-only integration in lang/.worktrees/0.6.x and Book main.

| Repository | Integrated source |
| --- | --- |
| lykn-lang/lykn | `438fdc2a94c3399004c62254dadeb9bacd160e02` |
| cnbbooks/lykn | `d805d824ca58cba83c2f4dfe1e07c94c028b0a32` |

## Verification assignments

Autonomous Mode. Luna 6 High CC reviews and builds the Book and checks
the changed lessons in HTML and EPUB. Sol 6.1 High CDC independently
reviews both deltas and exercises actual compiler outputs. The
coordinator owns integrated builds, the real filesystem companion,
Book fences, Git, hosted CI and live deployment checks. Dedicated
release scratch is target/promote-immutable with cc, cdc, lead and live
subdirectories. No delegated Git writes. No Python execution or parity
exception, Ruby, Fennel, Node or handwritten JS tooling. Use Lykn for
authored research controls and direct commands for ordinary gates.

## Rebuild

The integrated binary matched the accepted task binary at SHA-256
`986b832aaefb075b5082f197b0f6fe5b64ca594176a71f6b2455d62297236bbd`.
The existing generated fs directory was moved aside before invoking
the standard companion producer. Run
`91f40716-2a7d-43a0-9f02-72717b1170e0` rebuilt fs and named-options
in the release worktree. Both emitted JS products match the accepted
private build byte for byte. The real example, sync and async consumer,
exclusive creation, schema and shared-array controls passed.
The standard DD-37 comparison with Deno 2.7.7 measured 114,627 gzip
bytes, leaving 61 under the 112 KiB cap.

## Integrated checks

`make check` passed with 66 cited-path documents, Rust groups of
123, 300 and 1,483 plus integration suites, 1,963 combined tests
(121 steps) and 501 documentation tests. `make test-publishing`
passed. `bin/lykn dist` staged all five main workspace packages.
An offline consumer loaded those products and checked real frozen
values from both compiler entries. All 543 runnable Book fences
passed against this release build.

The Book tooling passed 15 tests. The first render hit a sandbox
lock denial. The same build with access to the configured Cargo
directory produced HTML and valid EPUB content. Both outputs contain
the six revised pages. The two target IDs absent from the previous
rolling EPUB also remain absent here. HTML targets work. See
[D-2612-EPID](../../backlog/discoveries.md) for the navigation issue.

The independent fixture initially reported 21 checks. Counting the
assertions gave 20 and the corrected checked and stripped runs both
passed. Public and browser also passed the same 20. The final graph
exercised eight checks including reexports and distinct loader identity.
A separate source comparison at `9640eba2` and `438fdc2a` reproduced
the same inference limit for an unconstrained generic singleton.
A fully applied binding works in both. Retain the original failures
and retries in the packet.

## Hosted verification

The final fetch still matched both expected parents. Ordinary pushes
advanced only the two requested branches. GitHub served both exact
tips. The first Book query returned an empty list during startup.
[Compiler CI](https://github.com/lykn-lang/lykn/actions/runs/51474259966)
passed all six jobs. [Book build and deploy](https://github.com/cnbbooks/lykn/actions/runs/51474265082)
both succeeded. The live chapter 10, 14 and 16 lessons and both HTML
anchors were verified. Rolling EPUB asset 931380810 passed ZIP and
lesson checks. Its SHA-256 matched GitHub's
`392ca3de9934cdc30a60bf3fd185381d46dd735a9914fc777abf62b3f54d5540`.

[Evidence](artifacts/promotion.tar.gz) · SHA-256
`067d19d09b4af9e4211e10b91dec3fba27533ff0330fedadb36921844c28dbb4`.
The packet includes the CC and CDC reports, integration logs, consumer
and producer receipts, exact job results and live checks. It excludes
the build cache and EPUB binary. [Project11 acceptance](../../project11-adt-research/arc05-parametric-callables-and-modules/arc-plan.md)
starts from these two green commits.
