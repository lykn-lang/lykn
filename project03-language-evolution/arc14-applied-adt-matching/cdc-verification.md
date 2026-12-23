# Arc14 · independent verification · December 22, 2026

## Re-entry at 64b8b2e8

**Private acceptance.** [Fresh independent verification](artifacts/typed-prefix/independent/README.md)
supersedes the initial PA-03 and PA-04 hold. The reviewer ran 39 sources
under both profiles with 390/390 checks on build and 390/390 on dist,
plus 78/78 classic observations. Each stage includes 200 compile
rejections, 38 successful check-only cases, 136 ordinary executions and
16 expected abrupt completions. All 152 generated file pairs matched.

The [coordinator's packet](artifacts/typed-prefix/README.md) retains
the before/after grid, the cold-cache failure and correction, complete
gates, size, ABI, Book and guide checks. The [closing report](closing-report.md)
records the three delivered increments and [final ledger](ledger.md).
Integration of the corrections is separate.

## Initial review at 5b895dcd

**Decision: hold L3.** The [independent review](artifacts/acceptance/independent/README.md)
found a concrete missed static check. The [acceptance review](acceptance-review.md)
maps all six claims. The scoped slice decisions are preserved in
[01](slice01-local-qualified-arms/cdc-verification.md),
[02](slice02-nested-evidence-guards/cdc-verification.md) and
[03](slice03-producer-boundaries/cdc-verification.md).
[Checksums](artifacts/acceptance/SHA256SUMS) cover the new evidence.

## What ran

- The coordinator verified compiler `5b895dcd` and the three-commit
  Book fast-forward to `9c769baf`. Separate Luna 6 High and Sol 6.1 High
  contexts exercised the Book before push. The coordinator verified
  the exact hosted workflow, live Pages and published EPUB. See
  [publication and scope](artifacts/acceptance/publication.md).
- In an isolated clean checkout of the same compiler, the coordinator
  ran [make check and bundle-size-check](artifacts/acceptance/compiler.tar.gz).
  Build, lint and tests passed, including 1,884 tests with 121 steps and
  495 documentation tests. The pinned Deno 2.7.7 browser measurement
  was 104,049 gzip bytes, leaving 6,543 under the authorized temporary
  108 KiB cap. No permanent budget change follows.
- Luna 6 High CC [replayed](artifacts/acceptance/composition/README.md)
  276/276 matrix and 72/72 nested observations per stage. Build and
  dist observations and 60 generated files matched. Classic runs are
  shared between stages. The classic bundle came from the pinned task
  checkout. These browser compiler runs used Deno. The earlier
  [interactive checks](slice03-producer-boundaries/artifacts/closure/README.md)
  remain separate.
- The coordinator reran the [ABI protocol](slice03-producer-boundaries/artifacts/composition/abi/README.md).
  [Outputs](artifacts/acceptance/consumers.tar.gz) record 11 compile cases,
  nine audit checks, eight runtime assertions, stripped execution and
  matching declaration files. Deno 2.9.6 accepted the valid typed
  consumer and rejected the readonly write (TS2540) and foreign owner
  (TS2322). One and multiple applications preserved singleton identity
  and the ordinary versus frozen replacement behavior. A fresh
  [cost probe](artifacts/acceptance/cost/README.md) compared emitted
  and bundled scripts. A clean repeat reproduced all 17 available
  helper and output hashes from the final run.
- A fresh Sol 6.1 High CDC context tested a different chain from a
  captured host value through reconstruction, expected match arms,
  a nested projection and a copied-object fallback. Both build and
  dist met 106/110 expectations. Four observations per stage reached a
  runtime exception where rejection was required. Classic reproduced
  the same issue. The independent reviewer isolated the selected value
  in a minimal example. The coordinator confirmed the strict dist Public
  failure against native check and inspected the prefix traversal.
  No Public stripped mode was counted. Preserve the earlier write-order
  attempt and its failures separately from the final totals.

## Limits and teaching

At the compiler pin, Guide 00 describes runtime checks under typed
bindings. Guide 05 ID-02 bounds local applied returns and distinguishes
compile-time rejection from removable assertions. Guide 15 covers the
native flag. Nothing in the relevant guidance for errors, references,
closures, projects or testing grants a typed prefix exemption. The
[Book lesson](artifacts/acceptance/publication.md) uses supported
consumers. Recheck guides and examples with the repair.

Retain the [known limitations](slice03-producer-boundaries/closing-report.md)
on direct throws in guards, native guarded formals, monomorphic
conditionals and unary minus. The original 31-source packet cannot
be reconstructed from aggregate counts. Its behavioral replacement
does not discharge the fresh failure. Future matrices should vary the
position of the *use inside the arm* independently of the position of
the match itself.
