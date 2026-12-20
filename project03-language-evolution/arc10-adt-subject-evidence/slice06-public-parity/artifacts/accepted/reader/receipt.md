# S06 Book reader verification

Book `262e1d3e703366db39dd9feee9a5483d8db22d72` is based on `5d259dc438b749dec4602919fc841e1df139ee21`.
The paths below describe the original reader run. To repeat it, substitute
the current language and Book checkouts and use the [probe](strict-public-diagnostics.lykn)
with the adjacent negative fixtures. The arbiter repeated all 30 blocks
and the [strict JS diagnostics](strict-book.txt) on `c2fdff160fb5e300373de03630dc3b5181bb5b9a`.
The blank diagnostic after the last successful result is trimmed in that receipt.
Six Book pages changed: §§10.6–10.7, §16.6, and §§33.4–33.6. The compiler
project used for final reader checks was
`/private/tmp/lykn-p03-a10.ibqxv6jL/compiler`, configured with its staged
JavaScript build. Its Rust CLI binary was
`compiler/target/debug/lykn`; the native CLI contract remains unchanged from
S05 and was independently checked with `s05/target/optimized`.

## Reader and diagnostic checks

The exact negative fixtures are in `s06/reader/negative/01-...` through
`07-...`. Each qualified-family case is now a `lisp,compile-fail` Book fence.
The Public fence gate verifies rejection, while the adjacent prose preserves
the route-specific diagnostic wording.

| Source | Strict JavaScript `lykn(source)` | Native `lykn check` |
| --- | --- | --- |
| `01-fielded-direct.lykn` | missing `(Delivery:Collected _)` | missing `(Collected _)` |
| `02-fielded-alias.lykn` | missing `(Delivery:Collected _)` | missing `(Collected _)` |
| `03-singleton-missing.lykn` | missing `(Reading:Value _)` | missing `(Value _)` |
| `04-wrong-owner.lykn` | `Missing` belongs to another type; expected `Record` | same owner mismatch |
| `05-same-owner-join.lykn` | missing `(Delivery:Collected _)`, `(Delivery:Waiting)` | missing `Collected`, `Waiting` |
| `06-abrupt-join.lykn` | missing `(Delivery:Collected _)`, `(Delivery:Waiting)` | missing `Collected`, `Waiting` |
| `07-fresh-recovery.lykn` | missing `(Reading:Missing)` | missing `Missing` |

The native and JavaScript diagnostics were read directly from their real
compilers. The public probe is `strict-public-diagnostics.lykn`; it calls the
configured package's `lykn(source)`. The native cases were checked with
`s05/target/optimized check`. The compile-fail fence asserts rejection, not
the diagnostic string.

`08-direct-any-policy.lykn` is kept separate. Strict `lykn(source)` accepts
this direct `:any` input; native `lykn check` rejects it because an explicit
`:any` subject requires an unguarded fallback. The Book keeps that policy
separate from qualified local-family parity.

Sequential `lykn test --docs <page> --fence lisp` runs against the final
configured compiler passed for:

- §10.2: 3 blocks
- §10.6: 3 blocks
- §10.7: 12 blocks
- Chapter 6.5: 6 blocks
- §14.4: 1 block
- §16.6: 4 blocks
- §33.4: 1 block
- §§33.5–33.6: no Lykn blocks

That is 30 executable blocks passed. The exact command form was:

```sh
PATH=/private/tmp/lykn-adt-parallel.bwAVnkxA/tools:$PATH \
  /private/tmp/lykn-p03-a10.ibqxv6jL/compiler/target/debug/lykn \
  test --docs /private/tmp/lykn-p03-a10.ibqxv6jL/book/src/part2/chapter10/7-exhaustiveness.md \
  --fence lisp
```

Only the page argument changes between the sequential runs. For the direct
Public probe:

```sh
PATH=/private/tmp/lykn-adt-parallel.bwAVnkxA/tools:$PATH \
  /private/tmp/lykn-p03-a10.ibqxv6jL/compiler/target/debug/lykn \
  run --allow-read \
  /private/tmp/lykn-p03-a10.ibqxv6jL/s06/reader/strict-public-diagnostics.lykn \
  /private/tmp/lykn-p03-a10.ibqxv6jL/s06/reader/negative/01-fielded-direct.lykn \
  /private/tmp/lykn-p03-a10.ibqxv6jL/s06/reader/negative/02-fielded-alias.lykn \
  /private/tmp/lykn-p03-a10.ibqxv6jL/s06/reader/negative/03-singleton-missing.lykn \
  /private/tmp/lykn-p03-a10.ibqxv6jL/s06/reader/negative/04-wrong-owner.lykn \
  /private/tmp/lykn-p03-a10.ibqxv6jL/s06/reader/negative/05-same-owner-join.lykn \
  /private/tmp/lykn-p03-a10.ibqxv6jL/s06/reader/negative/06-abrupt-join.lykn \
  /private/tmp/lykn-p03-a10.ibqxv6jL/s06/reader/negative/07-fresh-recovery.lykn \
  /private/tmp/lykn-p03-a10.ibqxv6jL/s06/reader/negative/08-direct-any-policy.lykn
```

## Rendered editions

Real mdBook HTML and EPUB output is in `s06/reader/render/final`. The HTML
page `html/part7/chapter33/6-parallel-compiler.html` contains the exact native
and Public diagnostic examples, links to Chapter 10.7, and the separate
`:any` note. EPUB entry `OEBPS/part7/chapter33/6-parallel-compiler.html`
contains the same text and page-level link to the existing
`OEBPS/part2/chapter10/7-exhaustiveness.html`. `unzip -t` reports no archive
errors. The renderer was mdBook and mdBook EPUB 0.5.4.

`git diff --check` passed. No compiler, planning or Guide 05 files were
changed in the Book worktree. The Book commit remains local.
