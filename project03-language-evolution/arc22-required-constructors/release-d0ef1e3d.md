# Arc22 · Compiler and Book promotion

[Local acceptance](closing-report.md) · [Reader scope](slice02b-reader-intent/closing-report.md)
· [Teaching and gate instructions](slice04-teaching-and-acceptance/closing-report.md)

On 2026-12-26 Duncan authorised both fast-forwards, validation, pushes
and hosted checks. The initial and pre-push fetches agreed on the two
bases. The lead used `git merge --ff-only` in both integration worktrees
and pushed the exact reviewed commits to their named refs without force.
No tag, planning branch or other source branch was pushed.

| Target | Base | Integrated SHA | Commits |
| --- | --- | --- | --- |
| lykn-lang/lykn release/0.6.x | ac262de0 | d0ef1e3d2c3f772af21d4e8ea36303365af81824 | 8 |
| cnbbooks/lykn main | ed248c7 | 5618abdbbd6bbe3831e9bd4e770c824c88512f3a | 1 |

## Integrated validation

The tree IDs match S04. Both ranges contain zero merge commits.
Binary diff digests match before and after the fast-forwards. The
refreshed release compiler matched the accepted binary byte for byte.

- `make check` passed with 2,490 Rust tests across 70 groups, 2,013
  language tests with 121 steps and 503 documentation cases. The
  committed path check passed on 66 documents with 601 historical
  citations. Pinned Deno 2.7.7 measured 117,923 of 122,880 gzip bytes.
- Recompiled the [reader observers](slice04-teaching-and-acceptance/artifacts/replay.md)
  on the release CLI and freshly built packages. All 140 main checks
  passed. The sorted 85 supplemental outcomes matched S02b.
- In Book main, `make test-build`, `make build-mdbook`, EPUB integrity,
  rendered excerpt checks and the Lykn audit-tool consumer passed.
  The tool tests covered 15 cases. The compiler checkout passed 553
  Book examples using `target/release/lykn test --docs "$BOOK/src" --fence lisp`.
  That command provides the testing macros. The earlier standalone BK29
  finding remains open.
- Sol 6.1 High CDC checked ancestry, identity and fresh behavior independently.
  Eight commands succeeded and seven were refused as predicted. The
  bounded review and exploratory failures are in cdc/verification.md.
  The lead separately held the two-line literal consumer constant across
  declaration syntaxes. Both binaries called `array(1, 2)` and failed.
  The expanded CDC case differs in qualified references and exception
  class. Keep the [literal finding](../../backlog/discoveries.md#d-2612-rval--lexical-names-can-capture-the-constructor-of-a-data-literal)
  and [checked constructor reference](../../backlog/discoveries.md#d-2612-tcrf--checked-binding-of-a-constructor-reference)
  open. Neither first appeared with the required clause.

## Hosted checks

GitHub readback matched both expected refs immediately after the pushes.
[Compiler CI](https://github.com/lykn-lang/lykn/actions/runs/52043902979)
and [Book build and deployment](https://github.com/cnbbooks/lykn/actions/runs/52043907844)
were selected by exact SHA, branch and push event.

All six compiler jobs succeeded. Both Book jobs succeeded, including
the rolling EPUB step and Pages deployment. The [live type chapter](https://cnbbooks.github.io/lykn/part2/chapter10/2-type.html)
contains the new constructor rule. The latest release lists
`lykn-latest.epub` at 143,779,046 bytes. The Book annotations flag
older GitHub actions running under the runner’s newer Node version.
The post-CI fetch matched both integration heads.

[Evidence archive](artifacts/release-d0ef1e3d.tar.gz) SHA-256
`2fa2c462d2b1e40095e134b15507374247062600780bae98e12c29fefeae9dea`.
It contains the pre- and post-FF digests, gate logs, focused sources,
CDC records and hosted job receipts. Rebuild the binary and packages.
The original local review and the six S04-era checksums remain unchanged.
