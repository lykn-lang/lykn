# F1 promotion receipt

On 2026-12-21 both local and GitHub target branches fast-forwarded to
the exact accepted [F1 compiler and Book](../closing-report.md).

| Target | Previous tip | Promoted tip | Hosted checks |
| --- | --- | --- | --- |
| Compiler `release/0.6.x` | `c11e41bf88dc3ad737304cb107819621aca9a437` | [`51bc61c1399a39a6bac515b865c99489242cccda`](https://github.com/lykn-lang/lykn/commit/51bc61c1399a39a6bac515b865c99489242cccda) | [CI 50881483904](https://github.com/lykn-lang/lykn/actions/runs/50881483904) |
| Book `main` | `60da4c0a275446f087259f9fd9a839067c890d35` | [`cbe9970732d2a6f570c2abfdf5af66794b8f5370`](https://github.com/cnbbooks/lykn/commit/cbe9970732d2a6f570c2abfdf5af66794b8f5370) | [Book build and deployment 50881481359](https://github.com/cnbbooks/lykn/actions/runs/50881481359) |

## Compiler CI

All six hosted jobs succeeded for the promoted SHA. They covered lint,
the combined Rust/JS/Lykn suite, documentation, all-features Rust
integration, publishing tests, and the DD-37 browser gate. Linux
measured **97,956 gzip bytes**, 348 below the 96 KiB cap. The accepted
Apple arm64 build measured 97,959 bytes under the same recipe.

The exact private candidate passed the full local suite before
promotion. The release checkout rebuilt all five packages with
`make fresh-artifacts` after fast-forward. Its binary matched the
accepted private release artifact at SHA-256
`0a82e5dce7ad762fa66296784a27c3e6444b7ed7fbbc86029cfc05182bdcfe32`.

## Book deployment

Both hosted jobs succeeded. [Pages deployment 8737006718](https://api.github.com/repos/cnbbooks/lykn/deployments/8737006718/statuses)
reported success at 1:34:20 p.m. Central for the exact promoted Book
SHA. The four changed chapters returned successfully and their
`main` content matched the verified local render byte for byte.
The local serve wrapper adds a reload script outside the chapter
content. The live in-app review verified the new §10.8 example and
followed its cross-reference to §16.6.
[Public §10.8](https://cnbbooks.github.io/lykn/part2/chapter10/8-option-result.html#a-fixed-case-field-can-hold-a-changing-reading)
and [public export lesson](https://cnbbooks.github.io/lykn/part3/chapter16/6-module-design.html#a-frozen-case-crosses-a-module-boundary).

The [rolling EPUB](https://github.com/cnbbooks/lykn/releases/download/latest/lykn-latest.epub)
was updated at 1:33:40 p.m. Central. GitHub asset `917536380` is
143,760,011 bytes. The downloaded file matched its published SHA-256
`a2db28dfc272d1ed8c24c1ef347d66ff62d202e86383ad5479df3d9bd78d37c8`,
passed ZIP integrity and contained the new applied Option lesson.

## Planning publication and handoff

The publication branch starts at the previously public planning tip
`5d088382`. Its pre-receipt head `042ac08d` replays eight patches
for the F1 close and L3 handoff. The replay changes only Project 03
Arcs 14 and 15 and matches the accepted local trees for those paths.
The canonical local planning branch retains its other work.

The [L3 handoff](../slice03-applied-producers/artifacts/l3-handoff.md)
now takes the promoted pair and both profiles into the migration census.
The compiler promotion made the opt-in profile available. The ordinary
writable profile remains the default, and L3 implementation retains
its own authorization and migration gate.
