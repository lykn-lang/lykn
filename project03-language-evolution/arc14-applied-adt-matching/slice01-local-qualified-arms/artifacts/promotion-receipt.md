# L3 Slice 01 promotion receipt

On 2026-12-21 both local and GitHub target branches fast-forwarded to
the exact [accepted Slice 01 pair](../closing-report.md).

| Target | Previous tip | Promoted tip | Hosted verification |
| --- | --- | --- | --- |
| Compiler `release/0.6.x` | `51bc61c1399a39a6bac515b865c99489242cccda` | [`b6f4a512d730f91c4ab7049bf8dfa5bf4c29aca9`](https://github.com/lykn-lang/lykn/commit/b6f4a512d730f91c4ab7049bf8dfa5bf4c29aca9) | [CI 50941580419](https://github.com/lykn-lang/lykn/actions/runs/50941580419) |
| Book `main` | `cbe9970732d2a6f570c2abfdf5af66794b8f5370` | [`08118b458ec1de3945dfab12214e896e5fba1a2c`](https://github.com/cnbbooks/lykn/commit/08118b458ec1de3945dfab12214e896e5fba1a2c) | [Book build and deployment 50941568343](https://github.com/cnbbooks/lykn/actions/runs/50941568343) |

## Compiler CI

All six hosted jobs passed for the promoted SHA. They covered lint, the
combined Rust/JS/Lykn suite, documentation, all-features Rust integration,
publishing tests, and the DD-37 browser bundle gate. The pinned Linux gate
measured **99,799 gzip bytes**, leaving 553 bytes under the temporary
98 KiB cap. The accepted Apple arm64 result was 99,803 bytes.
[Hosted size job](https://github.com/lykn-lang/lykn/actions/runs/50941580419/job/157258718942).

The local release checkout rebuilt all five packages using
`make fresh-artifacts`. Its native binary matched the verified private
artifact at SHA-256
`16c2968df56b256ca22ff2f550b5c18c6e3ad5ee8acf96bac3528f8e8898e295`.

## Book deployment

Both hosted jobs passed. [Pages deployment 8744080402](https://api.github.com/repos/cnbbooks/lykn/deployments/8744080402/statuses)
succeeded for the exact Book SHA at 7:09:06 p.m. Central.
In-app review followed the published §10.3 link into §10.8, confirmed the
new lesson and its five-line output, and saw the missing-sibling and
wrong-consumer examples. [§10.3](https://cnbbooks.github.io/lykn/part2/chapter10/3-match.html)
and [§10.8](https://cnbbooks.github.io/lykn/part2/chapter10/8-option-result.html#match-an-applied-result-locally).

The Book workflow updated the [rolling EPUB](https://github.com/cnbbooks/lykn/releases/download/latest/lykn-latest.epub).
Asset `918799711` is 143,760,915 bytes. Its downloaded SHA-256 matched
GitHub's asset digest
`bad1f26f670a9fecdd1a05d0be7c002e961eb4bc5e196433943e17b57af3dba8`,
ZIP integrity passed, and the book contained the §10.8 lesson and its
§10.3 cross-reference. The Luna 6/high contributor independently verified
the exact hosted run, deployment and EPUB.

## Planning publication and handoff

The publication branch starts at the previously public planning tip
`ebbc69cd`. Its pre-receipt head `56e1c31e` replays seven patches for
the L3 migration census and Slice 01 close. Sol 6.1/high independently
verified the matching Arc14 tree and packaged-size backlog, the preserved
public L1/L2 ledger entry, and the scoped paths. The canonical local
planning branch retains its unpublished work.

The [next Arc14 increment](../../arc-plan.md#slices-and-book-delivery) is
Slice 02, nested applied patterns and guards. The first nested witness
should carry both type arguments through `Result<Option<number>, string>`,
then exercise a missing `Option:None` path and fallthrough from a failed
guard. The published compiler and Book are the baseline for that separately
approved work.
