# Slice 11 Book census routing

Book pin `a83053c500fed491f9fe17c513179dd235c55ac9`.

Chapter 38 §1 specifies separate `api.lykn` and `app.lykn` files.
§3 produces `Ok` and `Err` values and also shows one consumer.
§5 shows another consumer in the app. The pinned Book tree contains
the chapter Markdown and its image. There is no tracked full
`shortn-ui` source project or actual Result provider linked by the
chapter. These pages form a multi-module teaching example and do
not establish a published package consumer.

For the paired Book update, keep the HTTP wrapper and UI wiring
separate and make the crossing explicit structural data. Use
`(obj :ok true :value value)` and
`(obj :ok false :error error)` in the wrappers. Teach both matching
arm shapes with `obj` patterns and a fallback for an unrecognized
reply. Complete the illustrated named imports where needed. Report
the chapter's complete-program limits and verify an actual finite
structural producer/consumer example without replacing the HTTP
service with a fake. The local nominal demonstration remains with
the complete recurring in-unit example in Chapter 10.

Root compiled the two real structural modules
[`book-structural-result-producer.lykn`](witnesses/book-structural-result-producer.lykn)
and
[`book-structural-result-consumer.lykn`](witnesses/book-structural-result-consumer.lykn)
through native, public Source and browser compiler routes at `124945c1`.
Each generated module pair ran in Deno and printed `saved abc`,
`failed offline`, and `unexpected response`. The test covers the
intended data boundary and fallback.

In-unit Result examples elsewhere can use explicit local
declarations and qualified cases after compiler activation.
Excerpts should state their prerequisites. Chapter 10 §7's open
fallback control keeps its independent purpose, and existing
qualified coverage claims remain bounded to tested routes.
Imported nominal identity, ABI and the optional Result library
remain with S12, Arc06 and Project11 respectively.

Chapter 29 §6 is a separate compatibility case. The real Lykn
doctest extractor sees the `lisp` snippets inside two four-backtick
Markdown examples. Its own test describes this limitation. Preserve its
`continue` template and qualify the actual local `Color` cases in the
two extracted blocks. Retain the unrelated bind/output extractor
example.

## Additional owner families in the Book

The declaration query across all tracked Markdown found 24 line-start
`type` forms in 16 pages, including the known CLI-extracted nested test
example and the literal classifier sketch. The broad Option/Result
query alone cannot find teaching examples using other owners.

- Chapter 2 §3 has a local Shape family and open `:any` arm with
  explicit fallback. Qualify the patterns, keep the fallback, and
  update the description of tag-only matching.
- Chapter 5 §2 has a declaration-only `Circle.Circle` example. Keep
  its typed constructor field. It needs no migration of a source
  case occurrence.
- Chapter 20 §6 produces and matches local Shape cases in one
  executable example. Qualify the cases and preserve ordinary
  class, output and open-input comparison behavior.
- Chapter 36 §§1–4 and §7 teach a Block intermediate representation
  used in separate parser and renderer modules. The parser includes a
  direct zero-case call `(Empty)`. The renderer also contains legacy
  short case patterns. Teach the declaration and parser/renderer
  functions as parts of the same `document.lykn` owner unit. Keep the
  CLI module separate and export an ordinary string-to-string render
  function. Migrate all Block case uses, render the zero variant as a
  qualified value/pattern, and rewrite the diagram and closed-family
  claim to match its actual scope. §5's separate CLI-local result
  family should use a local declaration. Keep declared-owner values
  out of the module interface.
- Chapter 37 §§1–3 and §5 use ShortUrl.Entry across the storage and
  routes examples. Keep `ShortUrl` private to `storage.lykn`, and
  use its constructor only there after validating plain inputs.
  Route, storage-module and KV interfaces use explicit structural
  records. Preserve the HTTP and persistence field names and add
  exact producer/consumer checks at those boundaries. The chapter
  currently gives the type more cross-file reach than local S11 supplies.
- The only tracked standalone Book Lykn source,
  `tools/book-audit/fences.lykn`, declares local Block and Scan. The
  file is labeled unverified. The exact baseline `lykn check` and
  native compile both exit 1 on receiver syntax at lines 54, 59, 66
  and 84. It is a separate broken contributor-tool draft, outside
  the reader-facing S11 lesson changes. Track its local ADT migration
  with a future repair that establishes its own real baseline.

The [Chapter 37 boundary witness](witnesses/book-storage-record-boundary.lykn)
used real Deno KV opened with `:memory:`. Native checked and stripped,
public and browser output each printed `https://example.com 41 0`
and then `false` for a malformed record. The compiled witness uses the
actual wire key `createdAt`. The
[dashed-key attempt](witnesses/book-storage-dashed-key-failure.lykn)
was an earlier real native failure: the property-existence test used
the literal `created-at` while the field was constructed and read as
`createdAt`. The record was never stored and the later read failed.
Keep explicit wire keys in the Book. Repair of the general compiler
normalization issue is a separate discovery.
