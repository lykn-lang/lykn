# Guard-aware usefulness promotion

On 2026-12-14 the Operator authorized promotion to `release/0.6.x` and
the Book, followed by publication of the planning close.

- The compiler release fast-forwarded from `7fb021a320762b9cfc7059081071ae29d6b7d015`
  to the exact independently accepted commit
  `115eb9a4f0bc14f697a977c67bf594ec0d8e7d44`. GitHub readback matched.
  [Compiler commit](https://github.com/lykn-lang/lykn/commit/115eb9a4f0bc14f697a977c67bf594ec0d8e7d44) ·
  [Release CI](https://github.com/lykn-lang/lykn/actions/runs/49381977303)
- Book `main` had advanced to `f6fc842f3c37d8147070f03c507c29d01e908c54`.
  The dedicated promotion branch rebased the reviewed Book commit
  `28643306cee56cd3151fd4149928359ecc6abdbf` onto that revision. The only
  changed file was chapter 10 §4, whose bytes matched the previously reviewed
  version. `make test-build` passed all 15 tests. The configured HTML and EPUB
  build and EPUB archive integrity check passed. mdBook retained its existing
  Mermaid version warning. Book `main` fast-forwarded to
  `26267637b77ca84429738314f0c92c231f564b3f`; GitHub readback matched.
  [Book commit](https://github.com/cnbbooks/lykn/commit/26267637b77ca84429738314f0c92c231f564b3f) ·
  [Pages and rolling EPUB workflow](https://github.com/cnbbooks/lykn/actions/runs/49382385151)
- Planning replayed the three Slice 23 commits onto GitHub planning
  `884c8a0fc9c5bc855e7ddd23177bbf5b51d4bff6` in an isolated worktree. The
  replay retained remote Project03 history and ledger entries and excludes
  unrelated local planning commits. The previous local close is `964f0667`.

The published refs contain the bounded guard warning and its lesson. The
recorded run links track hosted validation and Book publication. Wider ADT
coverage and edition-wide human review retain their existing gates.
