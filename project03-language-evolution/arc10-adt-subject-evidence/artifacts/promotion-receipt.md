# Arc10 promotion and Book deployment

On 2026-12-20 the operator authorized the compiler and Book promotions, followed by publication of the planning close after verification. Both targets fast-forwarded without new merge commits. The accepted revisions and deployed revisions are identical.

| Target | Previous upstream | Promoted revision | GitHub verification |
| --- | --- | --- | --- |
| Lykn `release/0.6.x` | `746202caef35ea18e27a3a20d7bff6b9fd4a3076` | [`c2fdff160fb5e300373de03630dc3b5181bb5b9a`](https://github.com/lykn-lang/lykn/commit/c2fdff160fb5e300373de03630dc3b5181bb5b9a) | [CI 50659061780](https://github.com/lykn-lang/lykn/actions/runs/50659061780) passed all six jobs |
| Book `main` | `33abd0697ae2aba797a30240b2accbb018ab1ee6` | [`262e1d3e703366db39dd9feee9a5483d8db22d72`](https://github.com/cnbbooks/lykn/commit/262e1d3e703366db39dd9feee9a5483d8db22d72) | [Build and deploy 50659065332](https://github.com/cnbbooks/lykn/actions/runs/50659065332) both passed |

## Integration checks

There were ten compiler and eight Book commits above their respective upstream tips. The local Book checkout first caught up with five already published commits. Fresh clones of the integrated branches passed `make check` and the Book's `make test-build`. The former included the cold embedded compiler test, 1,826 tests with 121 steps, and 491 documentation tests. The latter ran 15 preprocessor tests. The [composition report](../slice06-public-parity/artifacts/accepted/composition.md) retains the preceding migration, consumer and 620-program comparison.

The release CLI ran `lykn test --docs <page> --fence lisp` on the nine changed pages with executable blocks. All 39 passed. The counts for §§4.1, 6.5, 10.2, 10.6, 10.7, 13.2, 14.4, 16.6 and 33.4 were 7, 6, 3, 3, 12, 2, 1, 4 and 1. §§33.5–6 have no Lisp fences and were checked in both rendered editions.

The default mdBook 0.4.52 lacked a compatible EPUB backend. A restricted render also failed to retrieve the external licence image. With the workflow fonts, network access and mdBook and mdbook-epub 0.5.4, both editions built successfully. The Mermaid preprocessor warned that it had been built for mdBook 0.5.0. The delivered HTML matched the resulting local files.

GitHub CI passed lint, Rust integration, DD-37 bundle size, documentation, publishing pipeline and the combined Rust, JS and Lykn tests. The workflow finished successfully at 17:53:05 UTC. Both remote heads were confirmed with `git ls-remote`.

## Published Book

[Pages deployment 8708768623](https://api.github.com/repos/cnbbooks/lykn/deployments/8708768623/statuses) reported success for the Book commit at 17:51:17 UTC. All 11 changed pages returned HTTP 200 from [the live Book](https://cnbbooks.github.io/lykn/). The paths came from the changed Markdown files under `src/`, with the extension changed to `.html` and a cache key of `?arc10=262e1d3`. A recursive byte comparison against the local render found zero differences, including [exhaustiveness](https://cnbbooks.github.io/lykn/part2/chapter10/7-exhaustiveness.html), [mutation expressions](https://cnbbooks.github.io/lykn/part3/chapter13/2-cells.html) and [parallel compilers](https://cnbbooks.github.io/lykn/part7/chapter33/6-parallel-compiler.html).

The [rolling EPUB](https://github.com/cnbbooks/lykn/releases/download/latest/lykn-latest.epub) was updated at 17:50:49 UTC, size 143,753,211 bytes. Its downloaded SHA-256 matched GitHub's asset digest, `2e84cb4674b57a0407892ccd12a966c61ed7436dff5a56b787c566f4bcab95ad`. ZIP integrity passed. All 363 HTML files under `OEBPS/part*` matched the local EPUB byte for byte. The rolling asset can change with a subsequent Book build.

## Scope

The planning publication starts at `6c951889`. It includes the Arc10 record, its [retrospective](../cdc-retrospective.md), discovery entries, consumer obligations and the [original comparison](../../../project11-adt-research/arc03-parametric-type-contract/slice01-current-types-and-consumer-witnesses/artifacts/selected-case-control.md) with its four source inputs. Unrelated Project09 planning, the Slice 13 optimization and the broader parametric audit remain separate. No versioned release or package was published.
