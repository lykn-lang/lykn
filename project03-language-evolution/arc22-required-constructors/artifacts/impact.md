# Where the declaration shape matters

Surveyed 2026-12-26 on `lang/.worktrees/0.6.x`, branch `release/0.6.x`
at `692c6bdd`, and `book`, branch `main` at `ed248c7`. The private
forwarding change in `lang/.worktrees/p21-a02-composition`, branch
`codex/p21-a02-composition` at `ac262de0`, also touches the Public
expander, its embedded copy and callable tests. Recheck those on the
actual starting revision.

## Initial sizing

Each row counts tracked files with the literal text `(type ` using
`git grep -l -F '(type ' HEAD --` followed by the indicated pathspecs,
then `wc -l`. These overlapping samples include references, prose,
test strings and unrelated forms. They miss other whitespace and
constructed syntax. They measure review scope, not declaration count.

| Repository | Pathspecs | Files |
| --- | --- | ---: |
| Language | `'*.lykn'` | 24 |
| Language | `examples/surface` | 9 |
| Language | `test crates` | 72 |
| Language | `docs/guides skills/lykn` | 10 |
| Book | `'src/*.md'` | 24 |

## Cases that decide the scope

- `lib/named-options/mod.lykn` declares a private Role. Exercise it
  through an actual consumer. Include `examples/surface/result-pipeline.lykn`
  and `examples/surface/saved-composition.lykn` in the consumer check.
- `test/fixtures/semantic-roles/adt-exported-fields.lykn` wraps a
  declaration in `export`. In `examples/surface/imported-receipts/receipt.lykn`
  the declaration changes while `(exports (type Receipt))` stays intact.
  The object key in `test/fixtures/tail-try-contract/macros.lykn`
  also spells `type`. Check quoted data separately from executable macro output.
- Read `crates/lykn-lang/src/classifier/forms.rs` at `classify_type` and
  trace earlier Rust consumers. In `packages/lang/classifier.js` both
  classification and emission consume positional arguments.
  `packages/lang/expander-core.js` recognises direct declarations and
  checks parametric owners before ordinary emission.
- `packages/lang/producer-build.js` enumerates raw constructor positions.
  `packages/lang/checked-imports.js` builds private type forms from
  checked module information. Determine which side of the decoding
  boundary each uses. Keep one internal representation. Refresh
  `crates/lykn-lang/embedded/packages/lang` through the normal build.
- Start the teaching review with `skills/lykn/SKILL.md`,
  `docs/guides/00-lykn-surface-forms.md` and Book
  `src/part2/chapter10/2-type.md`. Follow examples into composition,
  exports and compiler chapters. Distinguish source syntax from internal
  representations. Keep historical planning evidence intact.
