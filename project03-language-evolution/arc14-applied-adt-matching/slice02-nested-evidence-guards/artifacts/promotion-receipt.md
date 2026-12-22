# L3 Slice 02 promotion receipt

On 2026-12-22 both local and GitHub targets fast-forwarded to the
[accepted Slice 02 pair](../closing-report.md).

| Target | Previous tip | Promoted tip | Hosted verification |
| --- | --- | --- | --- |
| Compiler `release/0.6.x` | `b6f4a512d730f91c4ab7049bf8dfa5bf4c29aca9` | [`36da0b1496e1ffd2024b519e9530421993cda201`](https://github.com/lykn-lang/lykn/commit/36da0b1496e1ffd2024b519e9530421993cda201) | [CI 50990500150](https://github.com/lykn-lang/lykn/actions/runs/50990500150) |
| Book `main` | `08118b458ec1de3945dfab12214e896e5fba1a2c` | [`92919b4d2c787f04a386672023a0e01c5f8f4486`](https://github.com/cnbbooks/lykn/commit/92919b4d2c787f04a386672023a0e01c5f8f4486) | [Publish 50990504405](https://github.com/cnbbooks/lykn/actions/runs/50990504405) |

## Compiler CI

All six hosted jobs passed for the exact promoted SHA. They covered
lint, the combined Rust, JavaScript, and Lykn suite, documentation,
all-features Rust integration, publishing tests, and browser bundle
size. The pinned Linux gate used Deno 2.7.7 and measured 100,526 gzip
bytes, leaving 10,066 bytes under the temporary 108 KiB cap. Its
DD-37 baseline measured 27,906 gzip bytes. The
[private size receipt](browser-size-close.md) records 100,530 bytes on
Apple arm64. [Hosted size job](https://github.com/lykn-lang/lykn/actions/runs/50990500150/job/157419688288)

The local release checkout rebuilt the native CLI and all five packages
with `make fresh-artifacts`. The release binary's SHA-256
`c4af77a80b57ca645ed0158df99206f1f0df64b85eb300589fc471a75102a46d`
matches the private technical verification artifact.

## Book deployment

The Book build and Pages deployment passed on the exact promoted SHA.
Pages deployment `8749766020` reached success in status `25498429581`
at 00:29:45 Central. The coordinator followed the live §5.5 link to
§10.8 in the in-app browser and found the nested lesson, its three
outcomes, and the missing `Result:Ok -> Option:None` case.
[Pages deployment statuses](https://api.github.com/repos/cnbbooks/lykn/deployments/8749766020/statuses)
[Published lesson](https://cnbbooks.github.io/lykn/part2/chapter10/8-option-result.html#nested-applied-result)

The Luna 6/high contributor independently verified the hosted run,
Pages status, and rolling EPUB. Asset `919978240` is 143,762,738 bytes.
Its downloaded SHA-256 matched the GitHub digest
`882377d53e3b0eb5f9916dfc8549130a335f090c82fee945d3c27ee9b13325e8`.
Archive integrity passed. The EPUB contains the nested lesson, its
explicit anchor, and the chapter 5 link. [Rolling EPUB](https://github.com/cnbbooks/lykn/releases/download/latest/lykn-latest.epub)

## Planning publication

The publication branch starts at public planning tip `b6218ba2`. Sol
6.1/high independently checked the six Slice 02 patches at pre-receipt
head `237c4ba5`. The published L1/L2 ledger entry and all unrelated
public paths are preserved. The canonical local planning checkout keeps
its unpublished work. Slice 03 retains its separate implementation
approval.
