# Chapter 10 · who chooses the type, and what can change?

Private Book branch `codex/p11-parametric-types-book` at
`719e5333223d941cbe5abcf1f49c22e3005cff6b`, parent `21528e6`.
The [earlier chapter](../../slice03-callable-relationships-and-gradual-boundaries/artifacts/book-receipt.md)
remains the starting point. All paths below are in that Book revision.

* `src/part2/chapter10/8a-parametric-types.md` now identifies the
  callable design as accepted and keeps constraints speculative.
* `8d-callable-relationships.md` adds the universal quantifier and rank-two
  contrast, contextual empty results, callback arities, the balance diagram,
  customer credit and threaded lookup, a broken callback diagnostic, two
  uses of identity and complete error-map, sequencing and fold definitions.
* `8da-what-stays-put.md` follows the callback into a box, takes a
  primitive and a reference snapshot, compares a copy with a constructor,
  tries a frozen Map and distinguishes owner, case, static instance and
  current facts. Invariance and effects follow from the experiments.
  The chapter index and the preceding lesson both link to it.

The [reader](read-fences.lykn) parsed [55 Lisp fences](reader.log) from
the seven `8*-*.md` pages of Chapter 10. Nine runnable programs were
extracted in order. The other 46 are explicit skips for generic previews,
partial examples, intentional errors and speculation. No current generic
support is claimed. In scratch with `probes` and `target` directories,
use the [same toolchain](controls.md#reproduction) and absolute BOOK root.

```sh
"$LYKN" compile read-fences.lykn -o target/read-fences.js
deno run --cached-only --config "$PROJECT" --allow-read="$BOOK/src" --allow-write=probes \
  target/read-fences.js "$BOOK"/src/part2/chapter10/8*-*.md
```

The release `lykn test --docs FILE --fence lisp` checks passed on all
three changed pages, seven runnable examples total. Separately, all
nine extracted programs were [executed](observations.json) in native
checked, stripped and Public output. Book 1–5 retain their previous
outputs. All three paths agree on the four new experiments.

| Program | Observed |
| --- | --- |
| [6](probes/book-6.lykn) | `true`, `17 23`, `false`, `17 17` |
| [7](probes/book-7.lykn) | `17 23 23` |
| [8](probes/book-8.lykn) | Same serialized fields, then `sample-17 other sample-18` |
| [9](probes/book-9.lykn) | `true 17` |

`make test-build` passed formatting, clippy and 15 tests. mdBook and
mdbook-epub 0.5.4 produced HTML and EPUB. The existing Mermaid
preprocessor version warning remains. The archive passed `unzip -tq`.
Inspected both outputs for the rank discussion, experiment results,
updated links and destinations. No device pagination, deployment or
unrelated Book-wide test claim. On activation update the [migration
sites](migration.md#expanded-census) and Guides 04–06 together.

After independent review, `bcd896d0444f047981070314e96d33db08b306b4`
clarifies that identity returns the very same customer object. The
re-extracted runnable inputs and reader log match the reviewed evidence
byte for byte. The arbiter rebuilt the Book and checked that the
clarification, link and owner-matching output appear in both formats.
Archive integrity passed again.
