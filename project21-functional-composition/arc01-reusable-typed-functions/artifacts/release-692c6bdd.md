# S05 integration and operator lesson

[S05 acceptance](s05-teaching.md) · [Release packet](release-692c6bdd.tar.gz)

On 2026-12-26 UTC Duncan authorized two fast-forwards followed by
validation, GitHub pushes and exact-commit CI before Arc02 generalisation.
Both starting points matched the freshly fetched branches. Both targets
were direct children of those tips. The lead verified all seven file
hashes and the two binary patches against the extracted S05 packet.
Both remote tips were rechecked before the non-forced pushes.

| Branch | Base | New head | Hosted result |
| --- | --- | --- | --- |
| Lykn `release/0.6.x` | ab1706ab | `692c6bdd68af301194035b292abb9db9dd527d0e` | [CI](https://github.com/lykn-lang/lykn/actions/runs/52001290770) |
| Book `main` | bf31620 | `ed248c792e0a5816a4a85c49a64d2334e163d388` | [Book](https://github.com/cnbbooks/lykn/actions/runs/52001295696) |

All six Lykn jobs and both Book jobs passed on the requested commits.
[From Threading to Composition](https://cnbbooks.github.io/lykn/part3/chapter13/5a-composition.html)
is live. The only difference in the served HTML was the search index
filename. The rolling EPUB (asset 948376158) passed integrity checks and
the new chapter matched the local EPUB byte for byte. Book Actions
reported nonblocking runner deprecations.

## Integration gates

- `make check` passed 2,478 Rust tests in 70 suites, 1,995 language
  tests with 121 steps and 502 documentation tests. The citation check
  covered 66 documents and 601 historical entries. The publishing target
  passed 836 across 54 suites with 91 filtered.
- The Deno 2.7.7 DD-37 gate measured 116,866 gzip bytes on Darwin
  aarch64, 6,014 below 120 KiB.

- The release export matched the captured compiler and three expander
  hashes. All 44 reader observations matched, including 32 executions
  and 12 rejections of the three earlier drafts. The full lesson stdout
  and stderr matched S05. Each of the two generic bind examples runs
  independently. Neither proves shared dispatch.
- A second replay covered 2,112 historical routes. Strict comparison
  against the previous release returned 1 for five warning-order
  differences. D-2612-UORD comparison found no other changes.
- A fresh fs delivery printed `Hello from Lykn.` Guide 06 passed 41 tests.
  Both runs from `skills/lykn` passed 13/13. The separate invocation
  from the export root passed 12/13 because it resolved the fs macro
  path relative to the wrong directory. See `skill-root.log`.
- Project-context Book tests passed 552/552. The standalone control
  passed 551/552, limited to D-2612-BK29's unresolved `testing` macro
  in Chapter 29. All 15 Book tool tests, HTML and EPUB builds and EPUB
  integrity passed. Local Chapter 13 composition HTML and EPUB text
  matched the accepted versions byte for byte.

Luna compared all landed files with the S05 hashes and exact call list.
Sol independently reproduced eight programs on four routes. All 32
observations and 32 emitted programs matched the accepted records
without normalization. See `target/p21-cdc/release-692c6bdd/verification.md`
and `SCORE.md`. Extraction reproduced the two patches, both lead scores
and three independent results.

## Reproduction

Extract this packet and the [previous release packet](release-ab1706ab.tar.gz)
into an empty parent. From `p21-release-692c6bdd` run the recorded Lykn
scorers. The final two comparison arguments are captured diagnostic
prefixes.

```sh
deno run --no-config --allow-read=export/target/p21-lead,example.log score.js >actual
cmp actual score.log
old=/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/target/p21-release-ab1706ab/export
new=/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/target/p21-release-692c6bdd/export
deno run --no-config --allow-read=.. compare-warnings.js ../p21-release-ab1706ab/export export "$old" "$new" >actual
cmp actual reviewed.log
```

The evidence SHA-256 is `93af4e076f2a95c4bfd858665384124984456218dd958fb44202bf25b8c9d802`.
