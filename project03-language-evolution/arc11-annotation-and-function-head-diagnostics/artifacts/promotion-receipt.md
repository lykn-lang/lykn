# Arc11 promotion and Book deployment

On 2026-12-21 both local branches fast-forwarded to the
[independently accepted pair](../cdc-verification.md). GitHub confirmed
the identical hashes. The compiler moved by two commits and the Book by
one, with no merge commits, force pushes or versioned releases.

| Target | Previous tip | Promoted commit | Workflow |
| --- | --- | --- | --- |
| Compiler `release/0.6.x` | `c2fdff160fb5e300373de03630dc3b5181bb5b9a` | [`ee48ef22b25b24bd97e9b6913c0c2dd5e60e9d3e`](https://github.com/lykn-lang/lykn/commit/ee48ef22b25b24bd97e9b6913c0c2dd5e60e9d3e) | [CI 50743499534](https://github.com/lykn-lang/lykn/actions/runs/50743499534) |
| Book `main` | `262e1d3e703366db39dd9feee9a5483d8db22d72` | [`c711761bd412c8b56eae98d3bad6c11a428c5488`](https://github.com/cnbbooks/lykn/commit/c711761bd412c8b56eae98d3bad6c11a428c5488) | [Build and deployment 50743568128](https://github.com/cnbbooks/lykn/actions/runs/50743568128) |

## Compiler and paired examples

A fresh clone of the integrated release passed `make check`. The
[Rust count](rust-gate.lykn) was 2,291 passed across 67 test reports,
with zero ignored or failed. The suite passed 1,829 tests with 121 steps
and documentation passed 491 tests. The first attempt stopped in
`lyk_runner_kernel_only` on a fixture output directory creation error
(OS error 22). Both tests passed serially, then under default scheduling,
then in the full default rerun without source changes. Cause unconfirmed.

The [replay](replay.md) passed 44 cases on all four routes and matched
all four new Book examples. The separate D-2612-QKEY control remains
excluded. The release checkout had an older ignored binary that still
panicked. After `make fresh-artifacts`, both corrected examples passed
native check. The old head and return list exited 1 at 1:7 and 5:12,
respectively. The built and source Public classifiers matched.

All six GitHub jobs passed, covering lint, Rust integration, the DD-37
browser bundle limit, documentation, publishing pipeline tests and the
combined Rust, JavaScript and Lykn suite.

## Published Book

The two changed pages passed six and four runnable fences respectively,
with one deliberate negative per page checked separately in the replay.
The fresh Book checkout passed `make test-build` including 15 tests.
The first restricted render could not fetch the licence badge. Rendering
with network access succeeded with mdBook and mdbook-epub 0.5.4 and
mdbook-mermaid 0.17.1. Mermaid warned that it was built for mdBook 0.5.0.
GitHub also warned about the Node 20 runtime of existing workflow actions.
Both Book jobs succeeded.

[Pages deployment 8719282683](https://api.github.com/repos/cnbbooks/lykn/deployments/8719282683/statuses)
reported success for the promoted Book at 06:32:43 UTC. Both live pages
returned HTTP 200 with the query `?arc11=c711761` and matched the local
HTML byte for byte.

* [§7.1 — Where do the parentheses go?](https://cnbbooks.github.io/lykn/part2/chapter7/1-func.html#where-do-the-parentheses-go)
  distinguishes a name from an application. The correction prints 42.
* [§10.2 — What does the function return?](https://cnbbooks.github.io/lykn/part2/chapter10/2-type.html#what-does-the-function-return)
  distinguishes the family from a field type. The correction prints 17.

The [rolling EPUB](https://github.com/cnbbooks/lykn/releases/download/latest/lykn-latest.epub)
was updated at 06:32:15 UTC. GitHub asset 914390464 was 143,754,237
bytes. The download matched GitHub's SHA-256
`4b6fe8c43ef27a10c9599890948e28a4287ad65916ec67c10c078f8f87ce17aa`.
ZIP integrity passed. All 363 HTML files below `OEBPS/part*` matched
the locally built EPUB byte for byte. Future builds replace this asset.

## Planning scope

The publication branch starts at `a1cc9f4c`. Its independently reviewed
pre-receipt tree at `c466e086` contains the 86 Arc11 files, 210 linked
Project11 Arc03 records and 15 related index, discovery and handoff
updates. The Arc11 and Arc03 trees matched the accepted local work.
The private Slice 13 composition note and records, and Project09's
work, stayed out of this publication. The next dependent step is
[L1](../../artifacts/parametric-delivery.md). No generic grammar or
frozen producer transition is enabled by this promotion.
