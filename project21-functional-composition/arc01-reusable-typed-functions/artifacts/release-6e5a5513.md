# S03 release and Book integration

[Acceptance](s03-composition.md) · [Release evidence](release-6e5a5513.tar.gz)

On 2026-12-26 UTC both remote tips matched the local clean integration
branches. Each target was a single commit ahead. The lead fast-forwarded
both branches, verified both diffs against the accepted patches, validated,
fetched again and pushed only the requested commits. Both GitHub refs
advertised the requested hashes.

| Home | From | To | Hosted result |
| --- | --- | --- | --- |
| Lykn release/0.6.x | 72d9a31c | `6e5a551336a356f23af1d52fc05c6b9244021138` | [Six jobs passed](https://github.com/lykn-lang/lykn/actions/runs/51894784283) |
| Book main | bce682b9 | `94d727e6f87ad82788c684ef71e85337cf682655` | [Build and Pages deployment passed](https://github.com/cnbbooks/lykn/actions/runs/51894787808) |

The [live chapter](https://cnbbooks.github.io/lykn/part2/chapter7/4-closures.html#returning-an-exact-signature)
contained the exact signature section and the generic capture example.
The existing Book workflow updates the rolling latest EPUB. The workflow
reported nonblocking GitHub Action runtime deprecations. Both workflows
finished before S04 opened.

## Local and independent checks

- `make check` passed on the release branch. Rust ran 2,476 tests in
  70 suites with none ignored or filtered, the language suite passed
  1,990 tests and 121 steps, documentation passed 503, and the citation
  check covered 66 documents with 601 historical entries. The overlapping
  local publishing target passed 836 across 54 suites, 91 filtered.
- Pinned Deno 2.7.7 DD-37 on aarch64 Darwin gave 116,709 gzip bytes,
  unchanged from the accepted build and 6,171 below the 122,880 cap.
  Release CLI e0216d81 and expander 47466f81 matched their accepted hashes.
  An isolated export used a fresh build before the shared Make staging
  completed. The shared staged copy was compared again after completion.
- Native checked, native stripped, Public and browser entry under Deno
  matched across 85 S03 inputs (340 routes). The separate 2,112 earlier
  routes had four exact permutations of known unused-warning pairs in
  the strict comparison, retained as exit 1. The scoped D-2612-UORD
  comparator gave zero other changes. All emitted programs matched.
- Sol 6.1 High independently reproduced the bounded S03 and S02e set,
  520 observations and 130 native checks including recorded boundaries,
  68 teaching controls, 27 product tests, 42 Guide 06 fences and four
  Book fences. The first run used a mistyped temporary directory. Its
  records are preserved separately. The corrected isolated run passed
  all 19 steps. Three score files and the teaching results matched the
  accepted records byte for byte.
- The Book passed 547/547 with the staged project. The separate standalone
  control again gave 546/547, limited to Chapter 29's unresolved `testing`
  import (D-2612-BK29). Book tooling tests, HTML, EPUB and archive integrity
  passed. Both rendered versions of chapter 7 section 4 matched S03 byte
  for byte. A fresh fs delivery printed `Hello from Lykn.` and all 13
  skill fences passed.

## Reproduction

Extract this packet and the [S03 packet](s03-composition.tar.gz) in an
empty parent. In `p21-release-6e5a5513`, the last two arguments represent
the captured paths in diagnostic stacks. The programs only need the
extracted data. Re-extraction reproduced all three logs byte for byte
and the two promoted patches matched the accepted patches.

```sh
old=/Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks/target/p21-lead/s03/final/export
new=/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/target/p21-release-6e5a5513/export
deno run --no-config --allow-read=.. compare.js ../final/export export "$old" "$new" >strict-2.log
test "$?" = 1
cmp strict-2.log compared.log
deno run --no-config --allow-read=.. compare-warnings.js ../final/export export "$old" "$new" >reviewed-2.log
cmp reviewed-2.log reviewed.log
deno run --no-config --allow-read=.. compare-factories.js ../final/export export "$old" "$new" >focus-2.log
cmp focus-2.log factories-compare.log
```

The independent receipt is in `target/p21-cdc/release-6e5a5513/verification.md`.
Release packet SHA-256
`197bc1c314962466dff288b7433495cf0fa042a0aa5494af2964b3cf4d1d6d5a`.
