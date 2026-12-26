# S04 release and Book integration

[Accepted comparison](s04-composition.md) · [Integration packet](release-ab1706ab.tar.gz)

On 2026-12-26 UTC the lead fetched the clean release and Book tips,
fast-forwarded locally, validated both worktrees and checked the remote
tips again. The three Lykn commits and one Book commit reproduced both
accepted patches byte for byte. The pushes named only the two target
refs and used ordinary fast-forward updates. The packet records the
advertised remote hashes and hosted job results.

| Branch | Previous | Verified commit | GitHub |
| --- | --- | --- | --- |
| Lykn release/0.6.x | 6e5a5513 | `ab1706abdd3a8cd8ba32b1c606db06c8a06ba738` | [CI](https://github.com/lykn-lang/lykn/actions/runs/51921187386) |
| Book main | 94d727e | `bf316209b6f28d79e959cf0849319338074c300b` | [Build and deployment](https://github.com/cnbbooks/lykn/actions/runs/51921190757) |

All six release jobs and both Book jobs passed at these commits. The
[live lesson](https://cnbbooks.github.io/lykn/part3/chapter13/4-threading.html#saving-the-steps)
matched the local HTML apart from the search-index filename. The
[rolling EPUB](https://github.com/cnbbooks/lykn/releases/tag/latest)
at asset 945306215 passed archive integrity. Its threading chapter
matched the local EPUB chapter byte for byte, and the adjacent chapter
retained the BAx example. See `rolling.log` for the archive hash. The
Book workflow reported nonblocking GitHub Actions runtime deprecations.

## Local evidence

- `make check` passed. Rust ran 2,478 tests in 70 suites with zero
  ignored or filtered. The language suite passed 1,995 tests with 121
  steps. Documentation passed 502. The cited-path check covered 66
  documents and allowed 601 historical citations. The overlapping
  publishing target passed 836 tests in 54 suites with 91 filtered.
- DD-37 measured 116,866 gzip bytes with Deno 2.7.7 on aarch64 Darwin.
  That is 157 bytes above S03 and 6,014 below the 120 KiB limit. The
  release CLI (66cb5cf1) and all three expander copies (4015f809)
  matched the accepted build. All ten changed source files matched.
- Native checked, native stripped, Public and the browser entry under
  Deno reproduced the S04 groups. The original 460 observations include
  196 executions, 208 expected rejections and 56 separately classified
  boundaries. The numeric and operand sets added 60 and 104 observations.
  All scores matched, including 8 lesson and 52 reading observations.
  The 36 contextual Result observations matched the accepted log exactly.
- Comparing 2,112 earlier routes against S03 gave five differences in the
  order of known unused warnings. Comparing against the accepted S04 export
  gave six. Both strict comparisons returned 1. The D-2612-UORD comparison
  allowed only those permutations and found no further differences.
  All 340 returned-closure observations matched both reference sets.
- The Book passed 551/551 in the staged project. Standalone passed 550/551.
  Only Chapter 29 section 7 failed to resolve the `testing` macro import
  (D-2612-BK29). All 15 Book tool tests, local HTML and EPUB builds and
  EPUB integrity passed. Both local editions contained the saved helper.
  The fresh fs example printed `Hello from Lykn.` and 13 skill fences passed.

## Independent checks

Luna 6 High compared all nine teaching files with the accepted hashes
and reviewed the source against the recorded outputs. Sol 6.1 High
independently verified both ranges, patches, compiler identity and
114 programs across four routes on Deno 2.9.6. The 456 observations comprise 198
executions, 250 expected rejections and eight preserved boundaries.
All 198 emitted programs matched. The independent comparison normalized
only capture directories and retained warning order. The six result
files matched the sealed S04 packet. These checks overlap the lead sets.
See `target/p21-cdc/release-ab1706ab/verification.md` and its sibling
`SCORE.md` in this packet for scope and replay instructions.

## Replay

Extract the packet into an empty directory. From `p21-release-ab1706ab`,
run the included compiled Lykn scorers with read access to the recorded
observations. Each command writes to standard output.

```sh
deno run --no-config --allow-read=export score-reviewed.js export >actual
cmp actual score4.log
deno run --no-config --allow-read=export temp-score.js export >actual
cmp actual temp-score.log
deno run --no-config --allow-read=export operand-score.js export >actual
cmp actual operand-score.log
deno run --no-config --allow-read=export teaching-final.js export/target/p21-lead/teaching/observations.json >actual
cmp actual teaching-final.log
deno run --no-config --allow-read=export readings-score.js export/target/p21-lead/readings/{observations,expected}.json >actual
cmp actual readings-score.log
```

Fresh extraction reproduced both accepted patches, the five logs above,
the six independent scores in `target/p21-cdc/release-ab1706ab` and the
reviewed S04 comparison. The independent rerun used the captured data
and the included compiled scorers, including the separate `post05` set.

Packet SHA-256 `79135d8eb12482ce1cf1d07cfe2987fda0e7c5cee2e90cddf668b2acece15489`.

## Reader decision

Review the immediate thread, a saved closure and the local binary helper
with Duncan. RF-05, FP-07, API selection and Arc01 acceptance remain open.
