# Verified release of the LS-05 compiler changes

[Arc01](../arc-plan.md) · [LS-05](ls05-composition.md) ·
[Previous release checkpoint](release-0c440763.md)

On 2026-12-25 the lead fetched GitHub and fast-forwarded the clean
`release/0.6.x` checkout in `lang/.worktrees/0.6.x` one commit from
0c440763 to `d1c82ab8bf8f2d17a83a4b333f92df01949434d2`. This matches
`codex/p21-a01-callbacks` in `lang/.worktrees/p21-a01-callbacks`. The
four changed paths and patch match the accepted source. The fresh release
CLI matched the tested task binary, SHA-256
`b1c59ace63c606965ce7f4b9bfffeafad68e216783c6781eb89136964d4eb734`.

## Validation

* `make check` passed 2,468 Rust tests in 70 groups, zero ignored or
  filtered, 1,978 JS and Lykn tests with 121 steps and 501 documentation
  tests. The citation gate checked 66 documents and 601 historical
  entries. The dependency report lists available updates.
* `make test-publishing` passed 836 tests across 54 groups. Its initial
  selector filtered 91 tests. These suites overlap. Nothing was published.
* Pinned Deno 2.7.7 and the original DD-37 baseline yielded 843,930 raw,
  389,502 minified and 115,242 gzip bytes, 7,638 below 120 KiB.
* A clean source export built in its own cache. The lead repeated 1,560
  observations across 26 groups from the [accepted packet](ls05-composition.tar.gz).
  Native checks, checked and stripped compiles, staged Public and browser
  compiles, output programs and run reports agree. The comparator normalizes
  only the absolute replay root in reports. This includes the previously
  recorded limits, failed executions and unsupported probes.
* CDC independently copied the binary and staged build. All 212 native
  and 212 staged observations met their expectations. See
  `release-d1c82ab8/verification.md` in the packet. Its header uses the
  earlier task date. The release checks and push ran December 25 local time.
  Compiler warnings for loop-used helper bindings did not prevent full
  populated results.

## GitHub

Immediately before the push the lead checked ancestry and patch identity
again. The normal push updated only release/0.6.x. The remote SHA matched.
[CI run 51864595664](https://github.com/lykn-lang/lykn/actions/runs/51864595664)
passed all six jobs on exactly this push. LS-06 started after the lead
checked the head, event, branch and all six conclusions.

## Replay

[Release packet](release-d1c82ab8.tar.gz) SHA-256
`dcb17ad0d0410d892098c0c2f9368d4cb43f783fe39a8f4f1386ad9887f7e5e4`. A dry packaging attempt passed exclusion options after
the file operands. The corrected invocation put options first and excluded
the copied CLI and package tree. No results rely on the discarded archive.
Extract the accepted and release packets together into a new directory.
The lead repeated the following comparison there and obtained an identical
report. The original roots in the last two arguments are text to normalize.

```sh
base=/Users/oubiwann/lab/lykn/lang/.worktrees
deno run --no-config --allow-read=five-final,export compare.js five-final export "$base/p21-a01-callbacks/target/p21-lead/five-final" "$base/0.6.x/target/p21-release-d1c82ab8/export" >observed
cmp observed compared.log
cmp release.patch five-final.patch
cmp release.patch release-d1c82ab8/committed.patch
```
