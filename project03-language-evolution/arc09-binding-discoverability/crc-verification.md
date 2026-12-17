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
