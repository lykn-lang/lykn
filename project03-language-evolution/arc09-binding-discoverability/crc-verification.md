# Independent Arc09 composition

Final local source is `421bf5230c42ec30411debd42b46f60edab2a3fc` on
`codex/p03-binding-discoverability`. Final local Book is
`de85d469d6d2af051c5341995a07bd08f71d18ac` on
`codex/p03-binding-discoverability-book`.

The independent Luna/high reviewer approved the S01 example change and
27-file census, applied the new source instructions to all three binding
choices and the interleaved-effects control, and independently reproduced
169 guide/skill doctests with seven skips and no failures. The Book teaching
and anchors were reviewed against the exact Book candidate. The three
worked invoice examples executed with the expected outputs.

CDC ran canonical `make check` on the final source pin: 2,199 Rust tests,
1,776 Deno tests with 98 steps, and 490 source documentation tests passed.
The compiler sources and packages are byte-identical to the Arc08 accepted
pin at `edc81976`. The exact Book passed 459 doctests with that compiler
and built HTML and EPUB with archive integrity and the preserved Chapter
4 anchor. [Example review](slice01-surface-examples/crc-verification.md)
· [Guide review](slice02-authoring-guidance/crc-verification.md)
· [Book review](slice03-book-guidance/crc-verification.md)

## Local release integration — 2026-12-17

Sol/high coordinated promotion and Luna/high independently reviewed the
candidate history and file scope. The source promotion replayed seven
accepted commits from `421bf5230c42ec30411debd42b46f60edab2a3fc` over
`release/0.6.x` at `8510de1eae6b72c888e7b26dcd583d61675cd5b6`. The Book
promotion replayed two accepted commits from
`de85d469d6d2af051c5341995a07bd08f71d18ac` over `main` at
`f745425741aa2d160ca338d4f7a09e910e89f9cd`. Both bases included recent
npm metadata changes. The independent review confirmed that all nine
patches matched by range-diff, with the prior commits and required
trailers preserved and only the expected 31 source and five Book paths
changed.

The real compiler and runtime passed the grouped mutation,
account transitions, and fish messages examples, including formatter
checks. Eleven focused Book doctests passed before promotion. Both
branches then fast-forwarded locally:

- Lykn `release/0.6.x` at `d8a4e4e47dd9835f705518fa73c0531e706eea2f`.
  Canonical `make check` passed 2,204 Rust tests, 1,776 Deno tests with
  98 steps, and 490 source documentation tests.
- Book `main` at `ea141dc1f9c87fc2d83084d162d39cb955ac8eb9`. The compiler
  from the integrated source passed all 461 Book doctests. `make
  build-mdbook` built HTML and EPUB, `unzip -tq` passed, and the rendered
  Chapter 4 binding anchor and grouped mutation examples in Chapters 36
  and 38 were present. The Mermaid preprocessor emitted a version
  compatibility warning and the build completed.

Both integration worktrees were clean after validation.
