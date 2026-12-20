# S03 Book reader receipt

## Scope

Book branch `codex/p03-a10-adt-subject-book`, starting at `2070462cf7d5d9321889fc7aa6af8a7667883bd2` and committed locally as `ef72051b51fe770bbf7d0bb58d941f2c22330b88`. The worktree is clean. Changed only `src/part2/chapter10/2-type.md`, `6-match-expression.md`, and `7-exhaustiveness.md`. The new example uses qualified `Reading:Missing` and `Record:Missing` values throughout, so it compares owner identity without mixing in unqualified legacy layout. S02's two native-only negative specimens remain unchanged.

## Native evidence

Commands ran from `$A/routes/replay/release`, with `$A=/private/tmp/lykn-p03-a10.ibqxv6jL` and `PATH=/private/tmp/lykn-adt-parallel.bwAVnkxA/tools:$PATH`. Positive and negative sources are preserved in `fixtures/`.

| Source | S02 corrected baseline | S03 draft1 |
| --- | --- | --- |
| `complete-singleton.lykn` | not rerun | `check` and `run` pass; output is `no reading`, `no record`, `true true true false` |
| `partial-singleton.lykn` (exact Book diagnostic) | `check` accepts | `check`, `compile`, and `compile --strip-assertions` reject with `non-exhaustive match: missing '(Value _)'` |
| `partial-after-inspection.lykn` (complete listing with the Reading `Value` row removed, inspection calls afterward) | `check` accepts | `check` rejects with the same missing case before inspection calls |
| `wrong-owner.lykn` (`Record:Missing` subject, `Reading:Missing` row plus fallback) | `check` accepts | `check`, `compile`, and stripped compile reject with `constructor 'Missing' belongs to a different type; expected a constructor from 'Record'` |
| `zero-field-call.lykn` | rejects | rejects with `zero-field case 'Reading:Missing' is a value and cannot be called` |

The `Reading` singleton is frozen and identical through `family:Missing` and `Reading:Missing`. The same-spelled `Record:Missing` comparison is false. CDC/root independent replay is pending on this preliminary candidate.

The reader prose states that current JS Public `lykn(source)` lacks this static singleton-origin check. This Book task did not claim or gate Public parity; S02's existing Public limitation text remains.

## Chapter fences

With `/private/tmp/lykn-p03-a10.ibqxv6jL/s03/target/draft1`, the real `lykn test --docs <page> --fence lisp` gates passed sequentially:

| Page | Blocks |
| --- | ---: |
| Chapter 4 `1-bind.md` regression | 7/7 |
| Chapter 10 `2-type.md` | 3/3 |
| Chapter 10 `6-match-expression.md` | 2/2 |
| Chapter 10 `7-exhaustiveness.md` | 3/3 |

The native-only `text` diagnostics are intentionally not fed through the JS doctest path.

## Render and inspection

Real mdBook 0.5.4, mdBook Mermaid, and mdBook EPUB 0.5.4 built both editions at `render/final/{html,epub}`. The EPUB renderer needed its cached cover badge at `render/final/epub/9153b4c90b399e71.png` and both provided tool directories on `PATH`. The first render attempt lacked `mdbook-epub` on `PATH`; the corrected render completed. mdBook warned that Mermaid was built against 0.5.0 while running under 0.5.4.

Inspected Chapter 10.2 and 10.7 in HTML and the Chapter 10.7 XHTML in EPUB. Both contain the singleton explanation, runnable source, native missing-case diagnostic, wrong-owner diagnostic and explicit current Public boundary. `unzip -t render/final/epub/Lykn.epub` reports no compressed-data errors. No PDF/Calibre build was used.
