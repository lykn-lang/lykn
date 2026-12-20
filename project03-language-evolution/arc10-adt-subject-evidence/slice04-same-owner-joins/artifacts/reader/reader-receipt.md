# S04 Book reader receipt

## Scope and inputs

Book branch `codex/p03-a10-adt-subject-book`, starting at S03 commit
`ef72051b51fe770bbf7d0bb58d941f2c22330b88` and committed locally as
`793d9e03f17dced9d90529eca822b7e598d99076`. The worktree is clean. Changed only
`src/part2/chapter6/5-conditional.md` and
`src/part2/chapter10/{6-match-expression,7-exhaustiveness}.md`. The lesson
uses the `Delivery` family with fielded `Collected` and `Shipped` cases plus
singleton `Waiting`. It shows a three-operand `?`, nested `if`, and `cond`;
explicitly contrasts mixed/open owners and a throwing branch. Native-only
negative specimens remain plain `text` fences while JS Public coverage lags.

## Real native results

Commands ran from `$A/routes/replay/release`, with `$A=/private/tmp/lykn-p03-a10.ibqxv6jL`; baseline was `$A/s03/target/end/lykn` and candidate was `$A/s04/target/draft2`. Deno runs used the provided Deno binary and cache. Exact sources are under `$A/s04/reader/fixtures/`.

| Control | S03 baseline | S04 draft2 |
| --- | --- | --- |
| `conditional-choice.lykn` | check/run pass | check/run pass; `checking route`, `Shipped: PKG-2048` |
| `conditional-choice-collected.lykn` | run pass | run pass; `checking route`, `Collected: PKG-2048` |
| `conditional-choice-missing.lykn` (complete nested choice with only `Collected` arm removed) | check accepts | check, compile, and stripped compile reject with missing `'(Collected _)'` |
| `join-missing.lykn` (same-owner `if`, `Shipped` row only) | check accepts | check, compile, and stripped compile reject missing `'(Collected _)'` and `Waiting` |
| `join-abrupt.lykn` (one `Shipped` result, other branch throws) | check accepts | check, compile, and stripped compile reject the same two siblings |
| `mixed-open-fallback.lykn` (`Record:Missing`, `null`, or `Delivery:Waiting`) | check/run pass | check/run pass; logs `outside Delivery` |

The `ship-now=false` example was run separately and selects `Collected`, so the chapter exercise reaches that branch. The route effect logs a string and does not receive the selected delivery.

The current JS `lykn(source)` Public API does not enforce these native conditional-join coverage diagnostics. The Book retains native-only diagnostic text and makes no Public parity claim.

## Chapter fences

Using `$A/s04/target/draft2`, the real `lykn test --docs <page> --fence lisp` gates passed sequentially:

| Page | Blocks |
| --- | ---: |
| Chapter 4 `1-bind.md` regression | 7/7 |
| Chapter 6 `5-conditional.md` | 6/6 |
| Chapter 10 `2-type.md` regression | 3/3 |
| Chapter 10 `6-match-expression.md` | 2/2 |
| Chapter 10 `7-exhaustiveness.md` | 4/4 |

## Render

Real mdBook 0.5.4, Mermaid and EPUB 0.5.4 rendered HTML and EPUB to
`render/final/{html,epub}` using the cached EPUB badge and supplied renderer
bins. The Mermaid binary warned that it was built for mdBook 0.5.0. Inspection
found that an ordinary Markdown link rendered as `.md` in EPUB; the source now
links to the generated `.html` target, which resolves in both editions. The
EPUB contains the Chapter 6 target, and `unzip -t` reports no compressed-data
errors. No PDF/Calibre build was used.

## EPUB page-link correction

The exact old Book pin was `793d9e03f17dced9d90529eca822b7e598d99076`. CDC found that mdbook-epub strips the target heading's `id`, so the old Chapter 10 link to `5-conditional.html#choosing-between-cases-of-one-family` did not resolve in EPUB. The focused follow-up commit is `c084a66` (`docs(book): link chapter 10 to conditional lesson`). It changes the prose to name the section and link to the containing `.html` page without a fragment.

Using `/private/tmp/lykn-p03-a10.ibqxv6jL/s04/target/optimized`, the real Chapter 10.6 fence gate passed 2/2. Real mdBook 0.5.4 and mdbook-epub 0.5.4 rendered both editions to `render/linkfix/{html,epub}`; the cached Creative Commons badge was copied into the EPUB output directory before the successful build. In HTML, the new link is `../chapter6/5-conditional.html` and the target heading exists. In EPUB, the extracted Chapter 10 link is also `../chapter6/5-conditional.html`; `OEBPS/part2/chapter6/5-conditional.html` contains “Choosing between cases of one family”. `unzip -t render/linkfix/epub/Lykn.epub` reports no compressed-data errors.
