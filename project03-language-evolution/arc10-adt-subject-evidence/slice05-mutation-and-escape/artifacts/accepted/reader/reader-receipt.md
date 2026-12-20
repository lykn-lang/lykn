# S05 reader receipt

Book source is on `codex/p03-a10-adt-subject-book`, based on S04a Book
`845371499f840e74e993f9c99a499bdc4a5ef2db`. The repaired candidate is
`/private/tmp/lykn-p03-a10.ibqxv6jL/s05/target/resumed` (SHA-256
`67320b62fc14e0ba5925edef81fcb7dd7c0668c437f30c091870bd0f5b157261`). It
reports Lykn 0.6.0. Reproducible native and docs commands used the real
candidate, Deno, and package mappings under
`/private/tmp/lykn-p03-a10.ibqxv6jL/routes/replay/release`.

## Reader checks

- `lykn test --docs <Book>/src/part2/chapter10/2-type.md --fence lisp` — 3
  blocks passed.
- `lykn test --docs <Book>/src/part2/chapter10/7-exhaustiveness.md --fence lisp`
  — 6 blocks passed, including the run examples through strict `lykn(source)`.
- `lykn test --docs <Book>/src/part3/chapter14/4-interop-spectrum.md --fence lisp`
  — 1 block passed through strict `lykn(source)`.
- Native `check` accepts the complete payload, cell, fresh, and recovery
  sources in this directory. `recovery-partial-book.lykn` rejects with
  `non-exhaustive match: missing 'Missing'`.
- Native checked and `--strip-assertions` payload runs print respectively
  `display: arg 'amount' expected number, got string` then `invalid amount`,
  and `value changed` then `invalid amount`. Cell runs print `empty` in both
  modes. Fresh and mutation/recovery runs print `41` in both modes.

## Rendered editions

Built with the real mdBook and mdbook-epub into
`/private/tmp/lykn-p03-a10.ibqxv6jL/s05/reader/render/final`. HTML contains the
checked output once, the stripped output once, and the page-level link to
Chapter 10. EPUB contains both changed chapter pages and the same page-level
link. `unzip -t .../epub/Lykn.epub` reports no archive errors.

The new missing-family specimens stay `text` until the JavaScript compiler's
static check catches them. Strict Public execution verifies positive runtime
examples only; native CLI `check` supplies the documented missing-sibling
result. CDC exact-head review remains independent.
