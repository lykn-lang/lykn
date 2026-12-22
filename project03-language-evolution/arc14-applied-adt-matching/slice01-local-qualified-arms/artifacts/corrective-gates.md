# Slice 01 corrective checkpoint

The first integrated candidate matched 195 targeted assertions over
315 route observations from 36 sources. Native checked and stripped,
strict Public and browser compilation agreed on both return forms and
the exact five-line §10.8 lesson. The missing sibling and wrong
consumer fences failed for their intended reasons.

Independent Sol 6.1/high review reproduced six additional gaps.

- [Arithmetic](numeric-construction.lykn) let both compilers treat NaN as
  evidence for a numeric payload. The checked consumer later rejected it.
- [A writable argument](mutation-call.lykn) passed Public checking after
  Object.assign replaced its field. Equality and completeness skipped the
  sparse array holes used by invalidation.
- [An ordinary call](unrelated-primitive.lykn) failed native checking outside
  any applied arm. The release compiler kept the ordinary runtime check.
- [Argument order](argument-order.lykn) let an earlier actual mutate a later
  applied argument. Both compilers accepted it and stripped native output
  printed the replacement string.
- [Lexical shadowing](shadowed-match.lykn) let Public mistake a local
  function called match for the language form.
- [Application results](applied-match-result.lykn) let the candidate use
  an applied result of a match as a typed binding initializer. This
  composition has a later acceptance checkpoint.

The first make check stopped at lint on four new Clippy diagnostics.
The independent Book review ran the actual new source fences. In-app
review followed the §10.3 link and verified separate output lines.
HTML and EPUB rendered successfully. The EPUB archive passed integrity
testing. The private Book commit is `08118b4`.

The official Deno 2.7.7 and esbuild 0.27.4 size gate measured 99,372 gzip
bytes, 1,068 over the unchanged 96 KiB cap. The Operator retains the cap
decision. See the [corrective assignment](../cc-prompt-iteration02.md).
