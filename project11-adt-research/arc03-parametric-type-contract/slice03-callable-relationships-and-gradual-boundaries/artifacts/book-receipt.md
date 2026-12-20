# From a missing customer to a promised comparison

Private Lykn Book branch `codex/p11-parametric-types-book`, based on
`262e1d3e703366db39dd9feee9a5483d8db22d72`. Draft `3d3f9f4c` and
link repair `936c313c`, then example reconciliation at
`21528e63e786b6623a0cfc9b342924dfd4b0c1a9`. Nothing published.
The Chapter 5 type keywords page links to Chapter 10. Its adjacent Option
and Result lesson now declares real local cases in place of the unsupported
auto-import claim. [S01](../../slice01-current-types-and-consumer-witnesses/artifacts/current-types.md#the-three-prelude-observations)
and RP-07 retain the package and prelude work.

## Teaching sequence

All six pages live under `src/part2/chapter10/` in that Book revision.
The five previews use a generic REST server and Lykn web app. There
are no project, company or customer identifiers from the source discussion.

| Page | Preserve on delivery |
| --- | --- |
| `8-option-result.md` | Local lookup and port parser, absence versus failure |
| `8a-parametric-types.md` | Weight, age, Option, Result, recursive tree, customer, type versus call, inferred and annotated bindings, success/error joins versus throw, argument/return context, insufficient dynamic context and alternative spellings |
| `8b-config-results.md` | Missing, null, invalid and zero timeout, four adapter signatures, nested matches, original causes and path, broken parse arm and correction |
| `8c-remote-data.md` | Lookup, denial, successful absence, zero budget, four cache states, request lifecycle and reuse across resources |
| `8d-callable-relationships.md` | Uncalled constant versus identity, two instances, callback slot, maps, fold, sequencing and converted errors, equivalent loader, captured write and erased evidence |
| `8e-future-constraints.md` | Comparator, maximum, sorted set, hash map, tree search, save, conversion, inline alternatives and laws. Keep this [speculative](../../../artifacts/where-constraints.md). |

## Evidence

The release documentation gate `lykn test --docs FILE --fence lisp`
passed the two local examples, two introductory examples and captured
write. Its generated tests check compilation. To establish execution,
[extract the fences](read-fences.lykn) and run [the real driver](probe.lykn).
The [reader log](read.log) covers 38 Lisp blocks in source order.
Five runnable blocks gave the same [outputs](observations.json) in
native checked, stripped and strict Public programs, respectively
`Hello, Alice`, `port 8080`, `0 g`, `42 42` and `42 changed`.
The remaining 33 are marked `lisp,skip` for design, deliberate errors
or fragments. Reader acceptance alone proves no type judgment.

To regenerate, use scratch with `book` pointing to the pinned checkout.
Copy the two Lykn drivers and the probes, then run the reader before
the [release commands](release-controls.md#repeat-in-clean-scratch).

```sh
"$LYKN" compile read-fences.lykn -o target/read-fences.js
deno run --cached-only --config "$PROJECT" --allow-read=book/src --allow-write=probes \
  target/read-fences.js book/src/part2/chapter10/8*-*.md
```

`make test-build` passed formatting, clippy and 15 tests. mdBook 0.5.4
and mdbook-epub 0.5.4 rendered HTML and EPUB. The Mermaid preprocessor
reported its existing 0.5.0 build-version warning. The first archive
retained six new Markdown hrefs as in D-2612-BEIL. The corrected build
passed `unzip -tq`. Source and archive inspection confirmed the six HTML
targets, the Chapter 5 bridge, all six repaired chapter links and the
examples in both formats. No backend fix, device reading test or full
Book fence sweep is claimed.

The final comparison with the original discussion restored the two-way
inference diagram, type-slot reference card, inline inspection alternative,
smaller ConfigError definition, illustrative diagnostic and HTTP status
field. All five extracted runnable programs remained byte-identical.
Rebuilt both formats and verified the changed passages and six links in
each. The diagram and sample error message are explanatory text.

## Gates still owed

PA-01–07 take the ADT and contextual examples. PG-01/02/04/05/07 take
callable, mutation and import guarantees. When implemented, turn each
complete supported example into an execution gate on both compilers.
Keep incorrect and ambiguous examples as diagnostic fixtures. Run both
loaders on real good and bad files and compare outcome, path, cause and
skipped effects. Use a real HTTP consumer before claiming the UI works.
Update Guides 05/06 with examples of definition, use, invalidation and
recovery. Keep optional API packaging with RP-07. No constraint lesson
becomes a promise from this draft.
