# CDC observations

Independent context: Sol 6.1 High CDC; implementation delegated to Luna 6 High
CC. This record preserves original observations and later independent runs.
It is supporting evidence, not an advance success verdict.

## Initial baseline — 2026-12-23

Source `/Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks`, branch
`codex/p21-a01-callbacks`, initial source HEAD
`c69dbae38678bd0ebf096cb9f0315c5c1e65827d`. Source clean when opened; only CDC
ignored scratch fixtures added for this run. The lead staged the baseline CLI.

Two source fixtures in ignored `target/p21-cdc/`:

```lykn
;; one.lykn
(bind pick (fn (:number value) (obj :value value)))
(console:log (JSON:stringify (pick 7)))
;; two.lykn
(bind pick (fn (:number value) (obj :left value :right (+ value 2))))
(console:log (JSON:stringify (pick 7)))
```

Commands from the source root, each invoked separately:

| Command | Exit | Observation |
| --- | --- | --- |
| `bin/lykn compile target/p21-cdc/one.lykn --strip-assertions -o target/p21-cdc/one-baseline.js` | 0 | Emitted one-field concise arrow. |
| `deno run --no-config --cached-only target/p21-cdc/one-baseline.js` | 0 | `undefined` plus newline, rather than the object. |
| `bin/lykn compile target/p21-cdc/two.lykn --strip-assertions -o target/p21-cdc/two-baseline.js` | 0 | Emitted `const pick = value => { left: value, right: value + 2 };`. |
| `deno run --no-config --cached-only target/p21-cdc/two-baseline.js` | 1 | `SyntaxError: Expected ';', '}' or <eof>` at 1:43. |
| `bin/lykn compile target/p21-cdc/one.lykn -o target/p21-cdc/one-checked-baseline.js` | 0 | Checked control compiled. |
| `deno run --no-config --cached-only target/p21-cdc/one-checked-baseline.js` | 0 | `{"value":7}` plus newline. |
| `bin/lykn compile target/p21-cdc/two.lykn -o target/p21-cdc/two-checked-baseline.js` | 0 | Checked control compiled. |
| `deno run --no-config --cached-only target/p21-cdc/two-checked-baseline.js` | 0 | `{"left":7,"right":9}` plus newline. |
| `shasum -a 256 bin/lykn` | 0 | `4844f9c6ea9ffc0eae6a8dfed6263f999b2522017eda35e4c2a2fe9169e5a061`, matching the pinned inventory CLI. |
| `bin/lykn compile target/p21-cdc/contexts.lykn -o target/p21-cdc/contexts-checked-baseline.js` | 0 | CDC's broader contextual fixture compiled. |
| `deno run --no-config --cached-only target/p21-cdc/contexts-checked-baseline.js` | 1 | `Unexpected token '['` at `const member = () => { value: 7 }["value"];` (line 19:34). |

These distinguish silent value loss from parse failure. They confirm the
current defect directly; they are not reused as candidate acceptance evidence.
The contextual failure shows why matching only the body's outer `object` head
would be insufficient. `contexts.lykn` also sets up nested/async, logical,
conditional, multi-body and normal-expression candidate controls; no claim is
made that baseline execution reached those later outcomes.

## Intake/reconnaissance failures

Read-only lookup attempts for `codegen/writer.rs`, `packages/lang/codegen.js`
and `packages/testing/helpers.lykn` failed because those guessed paths do not
exist. Resolved actual homes are `codegen/format.rs`, `packages/lang/compiler.js`
and `packages/testing/helpers.js`. A first S01 directory listing reported it did
not exist; the authorized open set was then created. No source repair or gate
claim depended on the failed lookups. Several combined framework/guide reads
were truncated; the implementation prompt guide and methodology were reloaded
separately, and the assignment's actual domain sections were read directly.

## Independent candidate runtime — 2026-12-23

Lead-built `target/release/lykn` SHA-256
`e6d9e43c0e4b58c79fbf8cf0c222ae500bed829635a4c63859244540d9b380cb`,
confirmed by CDC with `shasum -a 256 target/release/lykn` (exit 0). The source
is the initial HEAD plus CC's single-writer arrow/writer change; source commit
and final tests remain pending. Deno 2.9.6 stable (aarch64 Apple Darwin),
V8 15.0.245.2-rusty, TypeScript 6.0.3; rustc 1.97.0.

CDC fixture `target/p21-cdc/contexts.lykn` is reproduced here so this independent
run does not depend on survival of ignored scratch:

```lykn
(bind empty (fn () (obj)))
(bind one (fn (:number value) (obj :value value)))
(bind two (fn (:number value) (obj :left value :right (+ value 2))))
(bind nested (fn () (fn () (obj :leaf 42))))
(bind async-object (async (fn () (obj :value 7))))
(bind async-nested (async (fn () (fn () (obj :leaf 42)))))
(bind member (fn () (get (obj :value 7) "value")))
(bind logical (fn () (or (obj :value 7) false)))
(bind conditional (fn () (? (obj :truth true) 7 9)))
(bind trace #a())
(bind multiple (fn () (trace:push "once") 9))
(bind normal (fn (:any x) x))
(console:log
  (JSON:stringify
    (obj
      :empty (empty) :one (one 7) :two (two 7) :nested ((nested))
      :async (await (async-object))
      :async-nested ((await (async-nested)))
      :member (member) :logical (logical) :conditional (conditional)
      :multiple (multiple) :trace trace :normal (normal 5))))
```

Each command was invoked separately from the source root, all exit 0:

| Command | Observation |
| --- | --- |
| `target/release/lykn compile target/p21-cdc/contexts.lykn -o target/p21-cdc/contexts-checked-candidate.js` | Compiled checked contextual specimen. |
| `deno run --no-config --cached-only target/p21-cdc/contexts-checked-candidate.js` | Exact 12-field JSON below. |
| `target/release/lykn compile target/p21-cdc/contexts.lykn --strip-assertions -o target/p21-cdc/contexts-stripped-candidate.js` | Compiled stripped contextual specimen. |
| `deno run --no-config --cached-only target/p21-cdc/contexts-stripped-candidate.js` | Same exact 12-field JSON. |
| `target/release/lykn compile examples/surface/collection-folds.lykn -o target/p21-cdc/fold-checked-candidate.js` | Shipped consumer compiled. |
| `deno run --config project.json --cached-only target/p21-cdc/fold-checked-candidate.js` | `{"range":[-2,9],"single":[7,7],"empty":null,"date":"240207"}`. |
| `target/release/lykn compile examples/surface/collection-folds.lykn --strip-assertions -o target/p21-cdc/fold-stripped-candidate.js` | Shipped consumer compiled stripped. |
| `deno run --config project.json --cached-only target/p21-cdc/fold-stripped-candidate.js` | Same complete fold JSON. |

Contextual runtime oracle, exact stdout plus newline in both modes:

```json
{"empty":{},"one":{"value":7},"two":{"left":7,"right":9},"nested":{"leaf":42},"async":{"value":7},"asyncNested":{"leaf":42},"member":7,"logical":{"value":7},"conditional":7,"multiple":9,"trace":["once"],"normal":5}
```

CDC read the complete stripped generated program. Direct, nested and async
object arrows are grouped. Member, logical and conditional bodies group the
whole expression, as required. The multi-body callback retains its block,
pushes `once`, and returns 9; `normal` remains `x => x`. These runs establish
native runtime behavior, not Public/browser or a full gate.

## Independent teaching impact inspection

Book live read-only main is clean at
`34fc767034f0a59c1bb36cd5b9d4f414e4444c8a`. CDC searched the relevant Chapter
7/13/14/19/21 trees and source Guide 06/skill for anonymous functions, object
returns and arrow claims, then read Book Chapter 7 `3-fn-lambda.md`, Chapter 21
`1-iteration-protocol.md`, and Guide 06 ID-02 and the object-returning callback
example at lines 394–424. The repair restores the already taught `fn` expression
and callback contract; it adds no surface rule or user workaround. The shown
ordinary stripped arithmetic arrow stays concise. S01 therefore needs no
Guide/skill/Book edit. This is a bounded S01 impact disposition, not the full
Book/threading audit reserved for later increments. No Book files changed.

## Final frozen source checks — 2026-12-23

Final formatted compiler SHA-256
`2ea43e8b02bd09e94edb8ab81671132a8ebc8c4f385412ec89d665d109e86ada` was
verified independently for both `bin/lykn` and `target/release/lykn`. CDC copied
the latter to `target/p21-cdc/final-lykn` with `cp` and verified the same digest,
so the lead's concurrent bin refresh could not affect this replay.

CDC repeated all eight compile/execute commands in the candidate-runtime table
using `target/p21-cdc/final-lykn`, output names `contexts-final-checked.js`,
`contexts-final-stripped.js`, `fold-final-checked.js` and
`fold-final-stripped.js`. All exits were 0; both contextual runs produced the
same exact 12-field JSON above, and both fold runs produced the same exact
complete fold JSON. These are fresh final-binary observations, not relabelled
earlier runs.

On frozen source, CDC also ran the following independently with subprocess
access after the earlier documented sandbox failures:

| Command | Exit | Actual selected result |
| --- | --- | --- |
| `cargo test --all-features -p lykn-lang --test callback_expression_bodies -- --nocapture` | 0 | 1 passed, 0 failed, 0 ignored; test executes checked and stripped outputs. Initially waited on the lead's Cargo build lock, then completed. |
| `cargo test --all-features -p lykn-lang --lib codegen::emit::tests::arrow_` | 0 | 2 passed, 0 failed, 0 ignored; 1,488 filtered out. |
| `cargo test --all-features -p lykn-lang --lib codegen::format::tests` | 0 | 9 passed, 0 failed, 0 ignored; 1,481 filtered out. |
| `target/p21-cdc/final-lykn test test/forms/callback-expression-bodies_test.lykn` | 0 | 1 source file compiled; 2 passed, 0 failed after the final nested-fixture correction. |
| `git diff --check` | 0 | No whitespace errors in current source diff. |

The Lykn test directly executes native-compiled source. CC's phrase “Public
test route” in its execution record is not evidence for Public/browser; those
routes are established separately by the lead's integrated four-route replay.

## In-flight review feedback and dispositions

All occurred within the initial assignment before final proposed-done; no
corrective iteration was issued after a failed acceptance verdict.

- Lead and CDC identified an external `include_str!` fixture dependency from
  the native test into the repository root. CC inlined native test source in
  the allowed Rust test file. The root fixture attempt became unused and was
  removed, with baseline commands retained in CC's execution artifact.
- Lead and CDC rejected a vacuous `is-equal js js` and formatting-dependent
  cross-backend assertions. CC replaced them with semantic Lykn assertions.
  No existing normalizer was widened and no new route harness was added.
- CDC required persistence of the typed stripped regression, raw default and
  ternary starts, bound object call and nested async cases already in scope.
  Final Rust tests contain those controls; independent focused tests pass.
- CC reported production edits before regression addition, contrary to the
  requested order. Both independent original baseline failures and CC's
  old-CLI captures remain preserved. No source toggling or hidden redo occurred.
- CC's first broad library run selected 1,490 tests and hit 35 process permission
  failures (1,455 passed). The lead's subprocess-enabled 1,490/1,490 control
  resolves the substrate issue; it is separately attributed lead evidence.
- Native and Lykn test drafts confused a returned closure with its invoked
  result. CC fixed the native draft after execution failed. CDC caught the
  remaining Lykn occurrence during review; the lead authorized the one-line
  fix and treats its then-running gate as provisional. CDC independently ran
  the corrected Lykn test successfully above. The final full gate is lead-owned.

No production finding remains after final source inspection.

## Final gate reconciliation

The lead committed exactly the four reviewed source paths as
`f388e1494be9c30079b9d1a3f6e1eda2deccc0ed`; CDC rechecked the clean dedicated
branch and complete committed diff. It matches the independently focused-tested
tree, so the existing focused results remain applicable without a source delta.
The lead verified source-file and binary hashes on its final stable run.

CDC inspected `target/p21-lead/check-s01-final.log`: all Rust populations pass
(2,447 tests in the lead's aggregate), the new Rust callback test passes, the
corrected new Lykn tests are selected, the suite reports 1,969 passed with 121
steps and zero failures, docs report 501 passed and zero failures, and the log
ends “All checks passed (build + lint + test)”. Earlier provisional full-check
evidence is retained separately at `target/p21-lead/check-s01.log`.

CDC inspected `target/p21-lead/cited-s01.log`: 66 source documents passed on the
dedicated branch, with 601 historical citations accepted by the unchanged frozen
census. `target/p21-lead/bundle-s01.log` reports 114,627 gzip bytes within the
114,688-byte (112 KiB) budget; existing astring package conditional-order
warnings are preserved. Integrated four-route/history/context results and
replay packet are owned by `../artifacts/s01-integration.md` from the slice root.

One close-document patch attempt failed atomically because its final context
line did not exist. CDC checked that no file changed, then applied the corrected
patch. No source, acceptance criterion or issued prompt was affected.

All five S01 rows are met. Formal arc composition, integration/publication and
Duncan's arc acceptance remain with their higher-scale owners.
