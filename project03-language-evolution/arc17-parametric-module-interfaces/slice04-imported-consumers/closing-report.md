# M1 S04 · imported consumer acceptance · December 23, 2026

**IC-01 through IC-04 accepted privately.** Compiler
`c73f176c0fe09787fede2147f5f4ef2cf97b6741` and Book
`e95e09c00827c914e44ae323ab79a54f1338d279`. The [promoted producer](../producer-promotion.md)
remains the release tip. No push of this slice or the Book.

The same source definition, forwarded through a barrel, supports

```lisp
(bind (:Receipt :string) paid (Receipt:Issued "paid"))
(bind (:Bill :string) invoice paid)
```

The checked match prints paid. Two different failures explain what the
compiler knows. Bill of numbers changes an argument. Other of strings
from a second installation changes the owner. Neither assignment is
valid. A downstream declaration retains `Bill<string>` through the alias.

## Disposition

| Row | Basis |
| --- | --- |
| IC-01 | Rebuilt native products, host inputs, physical installation checks, aliases, unused dependencies, stale and inconsistent input controls |
| IC-02 | Independent checked, stripped and Public consumer matrices, real ESM, nested matches, both profiles and strict declaration clients |
| IC-03 | Public and browser package resolution, staged build and dist, isolated classic and ordinary code, co-resident page, unchanged DD-37 |
| IC-04 | Exact source and Book replay, guides, independent review and Project11 reception as evidence only |

Luna 6 High CC worked separately on native and Public. Sol 6.1 High CDC
verified the pinned products independently. The coordinator integrated
the changes and checked the full gates. See [review](cdc-verification.md),
[implementation and limits](integration.md), [failed attempts](cdc-retrospective.md)
and [reproduction](replay.md).

The committed full run passed formatting, make check including 1,953
Deno tests and 500 documentation checks, publishing tests, dist, browser
build, size check and input recheck. Focused guide checks passed 33 and
2 cases. Chapter 16 passed 10 standalone checks and the separate real
graph replay. The private Book built HTML and EPUB.

The [arc review](../closing-report.md) hands these results to Project11.
No claim for arbitrary imported functions, automatic typed module discovery,
a release artifact or library readiness.
