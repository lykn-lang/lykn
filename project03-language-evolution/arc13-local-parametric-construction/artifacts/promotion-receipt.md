# L1 and L2 promotion

On 2026-12-21 the compiler and Book branches fast-forwarded locally and on
GitHub to the exact accepted L2 pair. Each history includes its L1
checkpoint. The release branch promotion and the Book workflow's rolling
EPUB publication used the existing workflows.

| Target | Previous tip | Promoted tip | Workflow |
| --- | --- | --- | --- |
| Compiler `release/0.6.x` | `ee48ef22b25b24bd97e9b6913c0c2dd5e60e9d3e` | [`c11e41bf88dc3ad737304cb107819621aca9a437`](https://github.com/lykn-lang/lykn/commit/c11e41bf88dc3ad737304cb107819621aca9a437) | [CI 50846945405](https://github.com/lykn-lang/lykn/actions/runs/50846945405) |
| Book `main` | `c711761bd412c8b56eae98d3bad6c11a428c5488` | [`60da4c0a275446f087259f9fd9a839067c890d35`](https://github.com/cnbbooks/lykn/commit/60da4c0a275446f087259f9fd9a839067c890d35) | [Build and deploy 50846997294](https://github.com/cnbbooks/lykn/actions/runs/50846997294) |

## Compiler

The promoted source matches the [L2 accepted compiler](gates.md).
It includes the [L1 checkpoint](../../arc12-lexical-type-parameters/closing-report.md)
at compiler `06cc2343` and Book `b5bf4d1`.
The integrated L2 head passed the full local `make check` before promotion.
After the fast-forward, the local release checkout rebuilt the actual compiler
and all five built packages with `make fresh-artifacts`. The rebuilt compiler
passed five runnable fences in Book §10.2 and twelve in §10.8.

All six hosted jobs passed: lint, combined Rust/JS/Lykn tests, documentation,
all-features Rust integration, publishing pipeline, and the DD-37 browser
size gate. CI measured 95,844 gzip bytes on Linux, 2,460 bytes below the
96 KiB limit. The Apple arm64 measurement was 95,848 bytes, 2,456 below the
same limit. Both used the full browser entry point and Deno 2.7.7.

## Published Book

Build and deploy passed. [Pages deployment 8732647666](https://api.github.com/repos/cnbbooks/lykn/deployments/8732647666/statuses)
reported success at 10:33:57 a.m. Central time. Both published chapters
returned HTTP 200 for the `?l1-l2=60da4c0` queries and matched the local
rendered HTML byte for byte. The §10.2 cross-link opened the live §10.8
lesson in the in-app browser, where the callable example rendered.
[§10.2 — Defining Algebraic Data Types](https://cnbbooks.github.io/lykn/part2/chapter10/2-type.html)
[§10.8 — Option and Result](https://cnbbooks.github.io/lykn/part2/chapter10/8-option-result.html)

The [rolling EPUB](https://github.com/cnbbooks/lykn/releases/download/latest/lykn-latest.epub)
was updated at 10:33:18 a.m. Central time. GitHub asset 916802460 was
143,757,067 bytes. The download matched GitHub's SHA-256
`b219215b9f5e9197d4e997217823acf2f49ca8fc752ec0ef10b0c86ed0720df5`,
passed ZIP integrity, and contained byte-identical HTML for the two changed
chapters. GitHub emitted a deprecation annotation for existing workflow
actions targeting Node 20. Both Book jobs completed successfully.

## Planning scope

The publication branch starts at previously published `11c4d7b9`. The
independently reviewed pre-receipt head `6818a9a6` replays eight L1/L2
commits with unchanged patches. Its 91 changed files are the Arc12 and Arc13
plans and evidence, their Project03 and Project11 roadmap entries, the
packaged-size backlog, and discovery D-2612-FBRK. The viewport work and
private Slice 13 records are outside the published range.

The [Project11 ledger](../../../project11-adt-research/arc04-local-parametric-adts/ledger.md)
receives PA-01 and the verified local-construction scope of PA-02/05.
Applied matching, inference through call results, generic callable binders,
imported evidence, and producer migration have separate gates.
