# Arc11 independent verification — preliminary d80e2426

2026-12-20. Sol 6.1/high CDC context, independent of the Luna implementers
and integrating arbiter. Compiler source is clean at
`d80e24260f99152c812218dc10de69fe92a1923b`; Book is clean at
`c711761bd412c8b56eae98d3bad6c11a428c5488`. No product changes, builds or
commits were made by this reviewer. Final acceptance is **withheld**: the
combined native traversal rejects valid class and raw-object syntax.
The arbiter has returned the traversal for repair. A repaired pin requires a
fresh affected review; this record preserves the failed candidate explicitly.

## Reproduction and source review

Read the entire nine-file compiler diff from `c2fdff16` to `d80e2426`, the
two Book changes, governing plans/prompts, and eight RA/FH ledger rows.
Retain `preflight.md` and its independently rerun 40 original witnesses for
RA-01/FH-01: their source, method and release identity are unchanged by the
new candidate. The census covered the pinned Book and unchanged tracked Lykn
source population; its five stale unsupported Book-tool returns remain
separate migration debt.

The native lexical-region change enforces the binder's atom-name invariant;
native classifier diagnostics now point at the name/list annotation spans.
Public and embedded classifier copies and the built Public classifier compare
byte-for-byte. Existing atom-return compatibility is retained. Public's
list-return guard is applied during callable clause owner capture and genfunc
emission. Anonymous fn/lambda/genfn have positional params/body rather than
named `:returns` clause syntax; their valid behavior and nested invalid named
definitions must be checked separately.

The problematic native change extends the existing anonymous-parameter
validator to named headers. Its `as_form_head` test plus partial traversal
exceptions does not establish that every encountered list is an executable
function definition. Confirmed counterexamples follow.

Copied the real integrated `bin/lykn` to this reviewer's target directory;
both copies SHA-256
`7a755b6e617dae07261bc08f73a384b68868d7faec8eedad389a69ac115daf4f`.
`roles.lykn` invokes native check, checked and stripped compile, strict Public
and browser compilers, and executes every successful output in fresh real
Deno processes. The same emitted Lykn driver ran against the original release
config/module and integrated pair config/module. Environment is the prepared
PATH/DENO_DIR/offline environment in `preflight.md`. No canonical build was
restarted or modified. Raw results are in `role-baseline/target/roles.json`
and `target/roles-d80e2426.json`.

## Confirmed regressions

* `(class C () (func () (return 42)))` and the identical method named
  `genfunc` pass all five original check/compile routes; d80e2426 rejects all
  native routes. Public/browser still pass. The class-method form is being
  mistaken for a surface function declaration.
* `(bind value #o((func (+ 20 22)))) (console:log value:func)` passes all
  five original routes and all successful output executions print 42.
  d80e2426 rejects all native routes while Public/browser still pass. The raw
  object property pair is being mistaken for a function declaration.
* `(import "./dependency.js" (func)) (console:log func)` passes original
  native check and fails d80e2426 check at the specifier list. Its original
  native compilation already reports `func requires at least a name` at
  1:27, so the candidate propagates that pre-existing compile-only
  misclassification into check. It is not a clean compile regression.
  Public/browser compilation and execution print 42.

Class method and constructor parameters named `func`, exports of an ordinary
binding named `func`, valid empty args, a named generator and fn/lambda/genfn
positive controls remain accepted. Nested malformed names and list returns
inside anonymous function bodies reject across all five candidate routes.

## Eight-row disposition at this candidate

| Row | Disposition and evidence strength |
| --- | --- |
| RA-01 | **Done, reproduced.** Original native loss/Public undefined fallback and supported named control replays are in `preflight.md` and original S02/S03 observations; stale Book tooling is classified explicitly. |
| RA-02 | **Pending repaired-pair verification.** Direct classifier guard and span tests inspected. Current nested list returns under fn/genfn reject on all five real routes, but the shared traversal is being replaced after valid-input regressions. Broader representative replay awaits the repaired pin. |
| RA-03 | **Not accepted at d80e2426.** Valid raw-object `func` data and class methods are newly rejected natively; valid anonymous/empty/generator/export controls otherwise reproduce. |
| RA-04 | **Pending Book/canonical gate evidence.** Guide05 and Chapter10 source diff inspected; complete working/failing sources are present. Rendered HTML/EPUB inspection remains for final review. |
| FH-01 | **Done, reproduced.** Original minimal atom/list pair independently reproduces native panic versus Public diagnostic; source invariant violation is the pre-classification projection of a non-atom name through source function regions. |
| FH-02 | **Pending repaired-pair verification.** Source atom-name guard and located classifier errors inspected; nested malformed names reject on native/Public/browser routes. A replaced traversal needs fresh negative and source-span replay. |
| FH-03 | **Not accepted at d80e2426.** Valid class methods named func/genfunc, raw-object pairs and import-specifier check regression. Method/kernel parameters, shadow/export basics and named generator controls pass. |
| FH-04 | **Pending Book/canonical gate evidence.** Guide06 and Chapter7 diff inspected; real positive/failing sources are present. Rendered HTML/EPUB and real pair examples remain for final review. |

Canonical `make check` was running at review time; the partial log is neither
a final pass nor independent evidence of a final pass. This document does not
close either slice or Arc11.
