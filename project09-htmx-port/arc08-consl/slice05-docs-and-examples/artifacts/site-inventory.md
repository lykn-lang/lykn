# Slice05 console site inventory

Baseline query: `git grep -n 'console:' HEAD` in source baseline
`946f61ab31b5a37150b95239f9683890fe0fdc3d` and Book baseline
`c76ab7102edd63fbdada648d5b9f1687f030c7dd`; captured complete hit lists at
`/private/tmp/arc08-s05-source-sites-baseline.txt` (293 lines) and
`/private/tmp/arc08-s05-book-sites-baseline.txt` (163 lines). The two query
files are line locators, not a substitute for review. Maintained source groups
and per-file totals are listed below; Book paths and counts follow. `console:`
inside generated JavaScript, shell examples, explicit compiler/token-tree
specimens, and native host fixtures requires the per-context dispositions
below rather than blind replacement.

## Maintained language source sites

| Path | Baseline matches | Disposition |
|---|---:|---|
| `README.md` | 3 | Migrated runnable taste to `consl`; syntax table describes package member use. Output kept as prose because a static package import cannot run through doctest's indirect-eval output matcher. |
| `skills/lykn/SKILL.md` | 4 | Candidate migrates ordinary examples to explicit imported `consl`; the two inaccurate/partial JS output displays are now precise emitted-behavior prose. The authoring-helper example is self-contained, stage-runs against the actual package, and documents default import, formatter ordering and variadic boundaries. Final focused gate passed 12/12. |
| `docs/guides/00-lykn-surface-forms.md` | 44 | Candidate migrates all ordinary runnable snippets to explicit imported `consl`; the colon syntax table and `js:call console:log` row retain native spellings as grammar/compiler instruction. Former paired outputs are prose, with nine exact before/after native CLI comparisons, including macro continuation block96. Corrected same-path `user:name`/`user:age` grouping was re-extracted and replayed against original block54; final gate 103/103, 3 skipped. |
| `docs/guides/01-core-idioms.md` | 20 | Candidate migrates ordinary examples; adds explicit LLM decision guidance for `log-lines`, formatter-first `log-lines-with`, native variadic calls, effects/errors, and branch/loop boundaries. Six native output rows were compared against staged consumers. Adding its new guidance fence shifts the six baseline output IDs `1,2,8,15,35,39` to current IDs `2,3,9,16,36,40`. |
| `docs/guides/02-api-design.md` | 10 | Migrated ordinary examples. Grouped only pure adjacent results and kept loop/native call boundaries; three native output blocks byte-matched. |
| `docs/guides/03-error-handling.md` | 18 | Migrated ordinary error/output examples, preserving native variadic calls and exception boundaries; two changed package-consumer outputs byte-match old native oracles. |
| `docs/guides/04-values-references.md` | 16 | Migrated ordinary examples; cell reads remain interleaved with mutations; three output blocks byte-match the staged consumer. |
| `docs/guides/05-type-discipline.md` | 12 | Migrated ordinary examples; type-level and native error-level examples remain distinct; two output blocks byte-match. |
| `docs/guides/06-functions-closures.md` | 8 | Candidate migrates ordinary calls with one import per runnable fence and keeps callback/effectful order. The two pure same-path calls in the overloaded `greet` example use `log-lines` over actual one- and two-argument calls, preserving dispatch. Former paired outputs are prose; both native output sites were run through a staged external consumer. Focused gate passed 38/38. |
| `docs/guides/07-async-concurrency.md` | 12 | Candidate migrates ordinary calls while preserving async scheduling, Promise/timer order, loops and callback boundaries; focused gate passed 31/31. |
| `docs/guides/08-performance.md` | 2 | Migrated with explicit imports; timer order remains observable. |
| `docs/guides/09-anti-patterns.md` | 19 | Candidate migrates ordinary calls while preserving branch, loop, catch/rethrow and copy/clone sequencing; the five former paired outputs are prose with root native-output replay. Focused gate passed 31/31. |
| `docs/guides/14-no-node-boundary.md` | 1 | Migrated with explicit import; native compiled output remains native JS. |
| `examples/surface/account-transitions.lykn` | 1 | Runnable module migration; the reviewed golden layout remains an unrepinned candidate. |
| `examples/surface/church-numerals.lykn` | 1 | Runnable module migration; preserve historical golden. |
| `examples/surface/closure-objects.lykn` | 1 | Runnable module migration; the reviewed golden layout remains an unrepinned candidate. |
| `examples/surface/collection-folds.lykn` | 1 | Runnable module migration after iteration02 released the hold; preserve reviewed layout. |
| `examples/surface/contracts.lykn` | 12 | Runnable module migration plus only two authorized safe-divide guards; preserve contracts and native order. |
| `examples/surface/data-types.lykn` | 14 | Runnable module migration; preserve baseline pre-output `Some` failure. |
| `examples/surface/factorial-cli.lykn` | 2 | Runnable module migration; the reviewed golden layout remains an unrepinned candidate. |
| `examples/surface/fetch-sequential-and-concurrent.lykn` | 1 | Runnable module migration; preserve effect order. |
| `examples/surface/fish-messages.lykn` | 1 | Runnable module migration; the reviewed first-adoption layout remains an unrepinned candidate. |
| `examples/surface/fizzbuzz.lykn` | 1 | Runnable module migration; preserve the notice and function-attached lead-in. |
| `examples/surface/geometry-and-units.lykn` | 1 | Runnable module migration; the reviewed golden layout remains an unrepinned candidate. |
| `examples/surface/goal-planning.lykn` | 1 | Runnable module migration; the reviewed golden layout remains an unrepinned candidate. |
| `examples/surface/guessing-game.lykn` | 1 | Runnable module migration; preserve historical golden. |
| `examples/surface/handler-replacement.lykn` | 1 | Runnable module migration; the reviewed first-adoption layout remains an unrepinned candidate. |
| `examples/surface/i18n-notifications.lykn` | 12 | Runnable module migration; repeated formatter work uses lazy formatter-first helper and 12 native output rows are byte-matched. |
| `examples/surface/in-memory-record-queries.lykn` | 1 | Runnable module migration after hold release; preserve reviewed layout. |
| `examples/surface/main.lykn` | 2 | Runnable module migration; preserve random value boundary. |
| `examples/surface/message-channel.lykn` | 1 | Runnable module migration after hold release; preserve reviewed layout. |
| `examples/surface/message-counter.lykn` | 1 | Runnable module migration; the reviewed golden layout remains an unrepinned candidate. |
| `examples/surface/message-ring.lykn` | 1 | Runnable module migration; the reviewed first-adoption layout remains an unrepinned candidate. |
| `examples/surface/recursive-functions.lykn` | 1 | Runnable module migration; preserve recursion lesson. |
| `examples/surface/short-circuit-macro.lykn` | 1 | Runnable module migration; preserve historical golden. |
| `examples/surface/showcase.lykn` | 6 | Runnable module migration; direct calls retained around baseline `Point is not a function` failure and its two preceding rows. |
| `examples/surface/threading.lykn` | 17 | Runnable module migration after hold release; preserve branches and baseline pre-output `str` failure. |

## Maintained Book sites

The 163 Book hits span these 79 exact paths (counts are from the complete raw
locator list). User-level snippets are migrated with one explicit package
import per runnable module/fence; language-reader/compiler/token-tree examples
retain original spellings when the token or native JavaScript behavior itself
is the subject. Book prose must distinguish package source names from
member-access grammar. Chapter27's no-import text/lykn DOM example stays an
actual development-shim specimen; imported DOM/event examples use compiled
ESM and an import map because the real shim indirect-evals. Chapter34 keeps the
compile-then-indirect-eval mechanism accurate. Ordinary lisp fences are checked
by the Book lisp fence gate; actual imports are separately checked through the
staged consumer route.

| Path | Count |
|---|---:|
| `src/conclusion.md` | 3 |
| `src/part0/chapter0/1-what-is-lykn.md` | 1 |
| `src/part0/chapter0/3-lisp-lineage.md` | 1 |
| `src/part0/chapter1/2-first-program.md` | 3 |
| `src/part0/chapter1/4-what-just-happened.md` | 2 |
| `src/part1/chapter2/2-the-kernel.md` | 3 |
| `src/part1/chapter2/3-the-surface.md` | 6 |
| `src/part1/chapter2/4-the-pipeline.md` | 7 |
| `src/part1/chapter2/5-the-reader.md` | 1 |
| `src/part1/chapter3/1-what-is-an-s-expression.md` | 2 |
| `src/part1/chapter3/2-five-node-types.md` | 2 |
| `src/part1/chapter3/3-prefix-notation.md` | 1 |
| `src/part1/chapter3/4-colon-syntax.md` | 3 |
| `src/part1/chapter3/5-camelcase.md` | 1 |
| `src/part1/chapter3/6-what-the-reader-doesnt-do.md` | 1 |
| `src/part2/chapter10/3-match.md` | 2 |
| `src/part2/chapter10/8-option-result.md` | 3 |
| `src/part2/chapter4/1-bind.md` | 2 |
| `src/part2/chapter4/3-scope.md` | 5 |
| `src/part2/chapter4/4-global-scope.md` | 1 |
| `src/part2/chapter4/5-shadowing.md` | 4 |
| `src/part2/chapter7/1-func.md` | 2 |
| `src/part2/chapter7/3-fn-lambda.md` | 2 |
| `src/part2/chapter7/4-closures.md` | 2 |
| `src/part2/chapter7/6-parameters.md` | 1 |
| `src/part2/chapter8/4-overlap.md` | 1 |
| `src/part2/chapter9/1-conditionals.md` | 3 |
| `src/part2/chapter9/2-loops.md` | 6 |
| `src/part2/chapter9/5-exceptions.md` | 2 |
| `src/part3/chapter11/5-unicode.md` | 1 |
| `src/part3/chapter12/1-colon-syntax.md` | 3 |
| `src/part3/chapter12/4-this-super.md` | 2 |
| `src/part3/chapter12/5-property-descriptors.md` | 1 |
| `src/part3/chapter12/6-enumerability.md` | 2 |
| `src/part3/chapter12/7-getters-setters.md` | 1 |
| `src/part3/chapter13/2-cells.md` | 3 |
| `src/part3/chapter14/2-kernel-passthrough.md` | 2 |
| `src/part3/chapter14/3-library-patterns.md` | 1 |
| `src/part3/chapter15/1-object-destructuring.md` | 1 |
| `src/part3/chapter15/2-array-destructuring.md` | 1 |
| `src/part3/chapter15/3-parameter-destructuring.md` | 4 |
| `src/part3/chapter15/4-spread-rest.md` | 1 |
| `src/part3/chapter17/2-promises.md` | 1 |
| `src/part3/chapter17/3-async-await.md` | 1 |
| `src/part3/chapter17/4-error-handling.md` | 1 |
| `src/part4/chapter18/3-object-methods.md` | 2 |
| `src/part4/chapter18/4-prototypes.md` | 1 |
| `src/part4/chapter19/5-iteration.md` | 3 |
| `src/part4/chapter21/1-iteration-protocol.md` | 1 |
| `src/part4/chapter21/3-genfunc.md` | 7 |
| `src/part4/chapter21/4-genfn.md` | 3 |
| `src/part4/chapter22/1-map.md` | 3 |
| `src/part4/chapter22/2-set.md` | 1 |
| `src/part4/chapter23/1-what-symbols-are.md` | 3 |
| `src/part4/chapter23/3-global-registry.md` | 2 |
| `src/part5/chapter24/4-methods.md` | 5 |
| `src/part5/chapter24/5-groups.md` | 6 |
| `src/part5/chapter24/6-lookaround.md` | 2 |
| `src/part5/chapter24/7-common-patterns.md` | 1 |
| `src/part5/chapter25/1-dates.md` | 2 |
| `src/part5/chapter25/2-json.md` | 1 |
| `src/part5/chapter25/3-math.md` | 3 |
| `src/part5/chapter26/1-what-is-proxy.md` | 1 |
| `src/part5/chapter26/2-traps.md` | 1 |
| `src/part5/chapter26/4-patterns.md` | 2 |
| `src/part6/chapter27/2-dom-selection.md` | 1 |
| `src/part6/chapter27/4-events.md` | 2 |
| `src/part6/chapter28/3-file-system.md` | 1 |
| `src/part7/chapter32/2-reader.md` | 2 |
| `src/part7/chapter32/3-compiler.md` | 1 |
| `src/part7/chapter33/2-classifier.md` | 1 |
| `src/part7/chapter34/1-how-it-works.md` | 1 |
| `src/part7/chapter34/3-errors.md` | 1 |
| `src/part8/chapter36/5-cli.md` | 2 |
| `src/part8/chapter37/6-server.md` | 1 |
| `src/preface/README.md` | 1 |

## Excluded tracked hits and meaning

The remainder of the source `git grep` population (1,075 baseline hits after
excluding the maintained source roots above) is partitioned by path prefix:

| Path group | Hits | Disposition |
|---|---:|---|
| `crates/lykn-cli/**` | 209 | Compiler/CLI source, tests, fixtures, and bundled plugin templates; retained as implementation/test expectations, not user guide migration. |
| `crates/lykn-lang/**` | 246 | Compiler implementation and compiler tests/fixtures; retained as host/intermediate representation evidence. |
| `examples/kernel/**` | 23 | Explicit kernel-level examples retain native console calls as kernel passthrough specimens. |
| `examples/plugins/**` | 19 | Plugin lifecycle/consumer fixtures test CLI stdout protocol and are not surface package examples. |
| `packages/browser/**` | 1 | Native JS browser shim implementation, outside Lykn source migration; its indirect-eval import limit is documented. |
| `test/expander/**` | 109 | Test output, macro/parser fixtures and assertions; retain exact expected input/output. |
| `test/fixtures/**` | 104 | Native compiler/runtime fixture inputs and expected output. |
| `test/forms/**` | 290 | Compiler/form tests and assertion strings; not maintained teaching examples. |
| `test/integration/**` | 27 | Integration fixtures and native output assertions, retained as host behavior. |
| `test/lib/**` | 15 | Library implementation tests, retained as native host contract. |
| `test/reader/**` | 1 | Reader/parser expectation. |
| `test/surface/**` | 30 | Surface compiler tests and expected output; not user-facing examples. |
| `tools/**` | 1 | Internal tool source; not user-facing documentation. |

The original source/Book locator snapshots are from `HEAD`, so they remain
baseline evidence after migration. Candidate residual checks and affected-fence
results are appended to `reproduction.md` as those batches finish.

## Final Book reconciliation at `f6fc842f3c37d8147070f03c507c29d01e908c54`

The 79 rows above remain the complete baseline Book path population (163
`console:` hits). Every ordinary maintained user-facing logging call in that
population was migrated to the explicit package binding. The remaining raw
`console:` matches were re-read against the final Book tree; they fall into
these retained contexts, not unconverted ordinary calls:

- Deliberate native/kernel demonstrations (seven files):
  `src/preface/README.md` (native kernel example),
  `src/part0/chapter1/4-what-just-happened.md` (explicit host/compiler
  specimen), `src/part1/chapter2/2-the-kernel.md` (kernel passthrough),
  `src/part1/chapter2/4-the-pipeline.md` (compiler trace),
  `src/part2/chapter4/4-global-scope.md` (global host binding),
  `src/part3/chapter12/4-this-super.md` (class/`this` host behavior), and
  `src/part3/chapter14/2-kernel-passthrough.md` (kernel boundary).
- Reader, grammar, compiler, or historical descriptions rather than package
  calls: `src/part0/chapter0/3-lisp-lineage.md`,
  `src/part0/chapter1/4-what-just-happened.md`,
  `src/part1/chapter2/5-the-reader.md`,
  `src/part1/chapter3/1-what-is-an-s-expression.md`,
  `src/part1/chapter3/2-five-node-types.md`,
  `src/part1/chapter3/4-colon-syntax.md`,
  `src/part1/chapter3/5-camelcase.md`,
  `src/part1/chapter3/6-what-the-reader-doesnt-do.md`,
  `src/part3/chapter12/1-colon-syntax.md`,
  `src/part7/chapter32/2-reader.md`,
  `src/part7/chapter32/3-compiler.md`, and
  `src/part7/chapter33/2-classifier.md`.
- `src/part7/chapter34/3-errors.md` refers to the browser's developer console;
  it does not demonstrate a Lykn package call.

The source guide rows above describe the accepted frozen language candidate;
layout/golden changes explicitly marked “unrepinned candidate” remain outside
Book status and do not imply that a golden was updated. The final Book
iteration13 commit changes only navigation prose, so it does not change the
site counts or executable-call dispositions.
