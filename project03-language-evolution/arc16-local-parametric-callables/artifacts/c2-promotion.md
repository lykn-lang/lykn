# C2 integration · December 22, 2026

The [assignment](../arc-plan.md) followed the [local review](../slice02-higher-order-calls/cdc-verification.md).
A fresh fetch found both local bases equal to GitHub. Both promotions
were fast-forwards with no merge commit or rewritten history.

| Worktree | Old head | Integrated head |
| --- | --- | --- |
| `lang/.worktrees/0.6.x` · `release/0.6.x` | `4c124abf` | [5ddf0e40](https://github.com/lykn-lang/lykn/commit/5ddf0e405e4b9738146d3cb3ae55472082373c78) |
| `book` · `main` | `9472482` | [b89c3c2](https://github.com/cnbbooks/lykn/commit/b89c3c2dbbb442986743f3417035db473fdc4b70) |

## Local gates

- [Coordinator evidence](promotion-c2/lead.tar.gz). `make check` includes
  1,445 library tests, 297 CLI tests, 1,913 JS and Lykn tests with 121
  steps, and 499 documentation tests. `make test-publishing` passed.
  After refreshing build, dist and classic, all four expander copies,
  CLI and classic hashes matched the accepted candidate. Deno 2.9.6
  ran the suite. The pinned 2.7.7 browser build measured 110,086
  gzip bytes, leaving 506 bytes under the existing cap.
- Book `make test-build` passed including 15 tooling tests. A fresh
  `make build-mdbook` produced HTML and EPUB. Both chapter hashes
  matched. The new EPUB passed integrity. Its archive hash differs
  across builds, so compare actual lessons and navigation.
- [Luna 6 High CC](promotion-c2/cc.tar.gz). The 14 examples and 28
  controls passed on six build and two dist routes, 336 observations.
  A first extraction lacked read access to the example. Preliminary
  invocations included an extra route. Only the exact final replay
  counts. Chapters 10.8 and 14.4 passed 28 enabled blocks with four
  skips. Guide 06 passed 40. The example gave `42 g`.
- [Sol 6.1 High CDC](promotion-c2/cdc.tar.gz). Independent integration
  review reproduced 2,134 observations, 27 erasure checks and eight
  Book checks. The initial facade hash comparison used a different
  file. The underlying expander matches. The nine extracted lessons
  match their original sources and oracles. The helper's unused binding
  warnings are retained. Counts overlap and describe observations.

## Hosted gates

The [compiler run](https://github.com/lykn-lang/lykn/actions/runs/51251542990)
passed all six jobs on the approved head. Both GitHub refs still
matched after fetch. This clears the C2 prerequisite for M1. The
[LI-01 gate](../../arc06-adt-modules-and-library-integration/ledger.md)
remains separate. The standalone review package passed nine additional
classic lesson replays from an extracted path.

The [Book build and deploy](https://github.com/cnbbooks/lykn/actions/runs/51251549460)
passed at the exact pushed revision. [Deployment 8781169759](https://api.github.com/repos/cnbbooks/lykn/deployments/8781169759/statuses)
reported success. The live chapters contain [Which slot changes?](https://cnbbooks.github.io/lykn/part2/chapter10/8-option-result.html#which-slot-changes)
and [What may the callback assume?](https://cnbbooks.github.io/lykn/part3/chapter14/4-interop-spectrum.html#what-may-the-callback-assume).
Both sections and their reciprocal links also appear in the downloaded
rolling EPUB asset 925866132. ZIP integrity passed and its SHA-256
matches GitHub's `f29f701aa30407e7670932452022424e0a556bf9d21074f6ee362009e5345687`.
These are content checks. No graphical review was performed.
The hosted Book workflow warns about older action declarations running
on Node 24. The local pinned build also reports a package condition
ordering warning. Both are retained in the logs.
