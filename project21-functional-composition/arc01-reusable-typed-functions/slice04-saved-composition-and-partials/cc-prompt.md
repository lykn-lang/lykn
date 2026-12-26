# S04 initial CC assignment — saved composition and explicit partials

**Intake approved. This assignment activates when CDC explicitly dispatches this
exact prompt with lead's planning commit. Do not execute before that dispatch.**

Project21 / Arc01 / S04. You are OpenAI Luna 6 High CC, reporting to OpenAI Sol
6.1 High CDC in Duncan's Autonomous Mode. Implement the bounded language and
teaching increment below; challenge a mistaken recommendation with evidence.
The [slice plan](slice-plan.md) is the behavioral contract and
[ledger](ledger.md) defines acceptance. CDC's dispatch identifies the active
assignment and planning pin.

## Homes and authority

Source: `/Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks`, branch
`codex/p21-a01-callbacks`, base `6e5a551336a356f23af1d52fc05c6b9244021138`.
Book: `/Users/oubiwann/lab/lykn/.worktrees/p21-a01-book`, branch
`codex/p21-a01-book`, base `94d727e6f87ad82788c684ef71e85337cf682655`.
Both were clean during author intake; recheck before writes. Planning lives in
`lang/.worktrees/planning` on `planning`. CDC owns planning and review; do not
edit its plans or ledgers. Return implementation notes to CDC for reconciliation.

Lead owns every Git mutation, full `make check`, committed citations, DD-37,
whole Book gates/rendering, historical probes and archive. You own source/tests,
focused task Cargo and staging until explicit freeze; do not share a build window
with lead. No writes on release/main, shared lead outputs or CDC scratch. Freeze
and return Cargo/staging explicitly before lead's full gates. No push, commit,
package publication, new public API or next-slice activation. At most five
substantive corrections; CDC records/preserves each numbered prompt before
dispatch. Do not hide regressions by calling repeated repairs an initial pass.

All new research tooling, helpers, fixture generation, orchestration, command
construction, validation, JSON and scoring logic **must be Surface Lykn**.
No Python execution is permitted; there is no parity exception. Do not substitute
Ruby, Fennel, handwritten JS/Node or shell scripting. Direct CLI/Git queries and
simple filesystem lifecycle are allowed. Product Rust/JS and their established
test homes remain the product implementation languages. Generated output belongs
under ignored `target/`. Use `target/p21-cc/s04/attemptNN` for candidates relied
on for review; retain failed/retried logs and outputs rather than overwriting them.
Durable evidence defaults to this slice's `artifacts/`; lead owns archival.

## Required reading and intake, before dependent edits

Resolve installed host skills by the current catalog; do not recreate personal
paths. The pinned source tree owns source guides. Recover truncated tool output
immediately with bounded contiguous reads until the complete required extent is
loaded. Record extent/source state and conditional applicability plus a concise
source-cited contract readback in `target/p21-cc/s04/intake.md`; this is evidence,
not an approval gate or a claim of comprehension. Complete preflight then execute
under the dispatched authority. After compaction, reload governing contracts
that are no longer reliably available. Never replace a required read with hashes,
headings, grep hits, another contributor's summary or redirected unread logs.

| Order | Category and material | Extent and purpose |
| --- | --- | --- |
| 1 | Required-full: this prompt, `slice-plan.md`, `ledger.md` | Exact active assignment, all rows and boundaries; check history matches dispatch. |
| 2 | Required-full: source `AGENTS.md` and Book `AGENTS.md` | Homes, tooling, source-first workflow and fence conventions. |
| 3 | Required-section: project `project-plan.md` “Definition of done”, “Boundaries and return to the ADT work”, “Workflow”; project `ledger.md` FP-03; arc `arc-plan.md` “Assignment”, S04 increment and paragraph following increments | Parent scope, actual composition, gates and exclusions. Load full named paragraphs/table row. |
| 4 | Required-section: project `artifacts/design.md` §§1–2, from “Ordinary composition” through before §3 | Stage timing, left-to-right order, partials, rank-one and no implicit semantics. Future fallible/transducer design is reference-only. |
| 5 | Required-full: preceding S03 `cdc-retrospective.md`; required-section: planning `backlog/discoveries.md` D-2612-FXCT | Follow-through, distinct attempts, timely read recovery; forwarding/construction effects stay bounded. |
| 6 | Required-section: host collaboration-framework project-management README “Autonomous Mode”; engineering-methods prompt-authoring “Required reading and CC intake”; testing “Test Behavior And Contracts” and “Failure Triage” | Existing role/independent evidence contract and discriminating behavioral tests. Load additional normative dependencies when triggered, not an unbounded history chain. |
| 7 | Required-section: installed `rust-guidelines` entrypoint selection rules and anti-patterns summary plus AP-09; `javascript-deno-guidelines` entrypoint and anti-patterns ID-01–04, ID-07, ID-15 | Use current toolchain/conventions, no panic fallback, no coercive numeric proof, receiver/cell distinction. If editing additional Rust/JS concerns, load their applicable chapters first. |
| 8 | Required-section: source `skills/lykn/SKILL.md` functions/closures, binding/discard, threading and colon/member access sections; Guide06 ID-02 exact slot subsection, ID-06/08/09/10/18–20/25–27 plus summary rows for changed guidance | Existing language idioms and teaching contracts; retain S03 useful content. |
| 9 | Required-section: source native `infer_expr` primitive/invocation cases and `higher_order_callback_arithmetic_requires_non_nan_evidence`, returned-closure and finite-capture tests; JS `inferExpression` callable/primitive cases and corresponding `test/forms/parametric-callables.test.js` returned, effect, capture tests | Actual implementation baseline. Read containing function/context needed for a correct local change. See recipe below for symbols. |
| 10 | Required-full: source `examples/surface/threading.lykn`; `test/surface/threading_test.lykn`, `some-threading_test.lykn`; Book chapter13/4-threading.md, 5-nil-safe.md | Repair actual assumptions while preserving working macros and useful conditional binding examples. |
| 11 | Required-data: lead `target/p21-lead/s04/base/export/target/p21-lead/{stages,scalars,throws,limits}/inputs` with corresponding base logs and generators `target/p21-lead/s04/{stages,scalars,throws}.lykn` | Inspect full small specimens relevant to the recipe/controls; enumerate their complete population before choosing product tests. Preserve irrelevant discovery candidates separately; do not promise every exploratory specimen should pass. |
| 12 | Conditional: Book chapter7/4-closures.md, 5-higher-order.md and 10-no-this.md; relevant chapter13 shared state/cells definitions | Before Book assessment/edits, read affected sections and necessary definitions. Preserve existing pure-pattern/exact-return teaching; do not normalize language defects through prose. |

Record disagreements/missing content before affected edits. Readback must connect
SC-02–06 to rigid/fixed inference, numeric safety, head binding and skipped calls;
SC-05/07/08 to construction/deferred execution, capture and exceptions; and
SC-09–12 to actual working teaching and independent closing gates. Cite sections,
not just a list of filenames. All required output must be visible in context.

## Binding outcome and boundaries

Deliver a **local** binary left-to-right unary composer in Surface source and
compare an explicit saved typed closure using `->`. Use the exact `pipe A B C`
shape in the plan, exact local typed stages or direct fn literals. Outer generic
parameters are rigid; each saved result keeps one scalar instance. Do not enroll
plain untyped lambda bindings or arbitrary named stages to force broader examples.

Local rank-one composition already works. The approved product delta is only:

- Exact callable result proof for `(* n k)` and `(* k n)`, where k is a numeric
  literal with **parsed/emitted finite nonzero value and abs(k) ≤9007199254740991**,
  and n has existing number evidence. Either written order is supported. Do not
  infer nonzero from spelling, a finite binding, arbitrary folded expression or
  runtime guard. Common decimal underflow-to-zero and negative zero reject.
- Result proof for the real builtin `=` with **exactly two** normally checked
  operands proved the same number/string/boolean scalar type. No type refinement,
  unknown/opaque escape, mixed-type proof, other comparison operator or blanket
  enrollment. Head binding/shadow/macro override must resolve normally.

No public API, package/dependency/import authority, grammar, arithmetic system,
predicate refinement, new emitter policy, effect system, syntax or holes. Preserve
S03 lifetime invalidation and exact invocation diagnostics. Preserve ordinary
untyped operations; failure to gain precise proof is not universal rejection.
Lead owns D-2611-NUMI/clamped large native integers, D-2612-LNUM exponent spelling
and emitted-value disagreement, and the unrelated conditional-arrow throw defect.
No repairs to those here. The literal cap and common decimal controls avoid
relying on them. Do not use exponent underflow sentinels for the required proof.

FXCT forwarding/mutation during factory construction stays separate. Use existing
`do` stage producers and local prefix throwers. Do not weaken opaque/mutable
capture fences or treat deferred template/method bodies as executed construction.
If a required real consumer reveals a material blocker, report the smallest case,
affected row and proposed narrow disposition to CDC before expanding scope.

## Recommended implementation spine

1. Establish the before-state of exact multiply/equality and preserve working
   local composer, explicit closure, timing and throw controls. Reuse existing
   native/JS test helpers. Native `analysis/parametric_construction.rs::infer_expr`
   has `+`/`-` proof beside String/template; JS `inferExpression` has the analogous
   `checkingCallback` block guarded by resolved head/env/shadow/declared facts.
   Add focused paired regression tests before the proof change.
2. Extend those primitive proof paths locally. Native uses `SExpr::Number`'s f64;
   JS reader stores a parsed Number for decimal numeric tokens. Use parsed value,
   finite/nonzero/cap checks. Infer the other operand through existing exact
   inference; do not add a second evaluator. Process/check operands in their written
   order and preserve normal nested diagnostics and effect invalidation. For
   equality infer both arguments via the same ordinary path, compare primitive
   facts, then return boolean. Do not let textual `*`/`=` recognition override
   lexical/macro resolution. A precise-looking annotation never substitutes for
   a proved body. No unrelated callback-result diagnostic narrowing/widening.
3. Exercise each representative path before scaling the matrix: exact `twice`,
   string predicate, local helper and explicit closure, a shadowed wrong operator,
   a skipped bad nested invocation and a decimal rounded to zero. Inspect emitted
   JS to ensure the numeric premise matches execution. Reuse the established
   native/JS invocation path for wrong inputs/arity and known result propagation.
4. Add real runnable `examples/surface/saved-composition.lykn` and explicit partial
   teaching there or in a small adjacent example. Use two distinct calls, stage
   producers, changed intermediate type and the explicit alternative. Repair
   `examples/surface/threading.lykn` to supply actual helpers/data and string
   methods; retain if-let/when-let examples. Use imported `consl` for ordinary
   lessons and actual data-last functions for ->>/some->>, not receiver methods
   pretending that the last inserted argument becomes their receiver.
5. Repair Guide06 ID-25–27 and relevant summaries; assess the adjoining capture,
   method and partial guidance. Repair the skill threading section. Teach saved
   closure versus immediate threading and compare the actual local helper for
   readability without inventing installed utilities. Scope Book repair to
   chapter13 threading/nil-safe and affected chapter7 guidance, only in its task
   home. Keep lisp fences and locally understandable inputs. Notify CDC of scope
   findings before expanding teaching edits.
6. Run focused native and paired Public/browser product tests plus relevant
   threading/discard/capture regressions. Run `cargo fmt --all -- --check` after
   formatting. Use the repository's existing embedded refresh target, fresh CLI
   and stage; compare source/mirror/staged bytes. Inspect formatter, generated JS
   and declaration/consumer behavior. Do not auto-accept snapshots. Freeze with
   source/file hashes, binary/stage identities and complete raw outcomes; explicitly
   relinquish task Cargo/staging so lead can run full gates. Continue reporting
   without new product mutations during review.

Local helper names/test organization are discretionary. A better internal
implementation preserving this entire contract may replace this recipe; explain
why and supply the same falsifiable evidence. Public semantics and scope are binding.

## Observable acceptance and regression controls

- Exact helper and explicit closure: add-two then twice at 3/8 →10/20; reverse
  →8/18. Number→String→direct scalar equality at 42/3 →true/false. Nest helper;
  test plain, explicit and simple alias storage. Two distinct consumers must run.
- Multipliers 2, -2, 0.5 and a common decimal tiny nonzero value in either order
  gain proof. Zero/-0, parsed-zero, infinity, oversized, unknown/opaque/mixed inputs,
  wrong op/arity and lexical/operator override do not gain builtin proof. Keep
  NaN admission guards and existing finite-addition controls. Valid result
  underflow to zero and infinity×finite-nonzero remain number results.
- Equality: number/string/boolean positive same-type operands; no new proof for
  !=, extra/missing arguments, unknown/opaque/mixed operands. A nested invalid
  exact call still reports its real call error. Let/parameter/match scopes and
  macro override cannot borrow the builtin fact; ordinary identity tests survive.
- Timing: producer trace exactly A,B at construction; no f/g yet. Two calls add
  f,g,f,g, without another A/B. Use `(do ... (fn ...))` and `log:push`, not set!
  inside a precisely retained callback. Lead's working throw specimens test
  argument/first/second/construction failure, source error identity and suppressed
  later side effects, plus lexical shadowing. Reconcile the old ternary boundary.
- Negative exact contracts: bad join, reversed rigid body, bad source/result,
  missing/additional/wrong args, erased opaque callable, mutable/alias lifetime,
  selected/skipped calls, standalone and generic neighbour. Keep S02/S03 error
  ordering and quote/lexical controls; no blanket unrelated traversal.
- Partials: explicit named closures fix first/middle/last positions. Observe fixed
  expression once versus body expression per invocation, a live cell versus scalar
  snapshot, shadows, 0/false, multi-clause dispatch and wrong arity. `_` remains
  discard and cannot become a placeholder. Host method extraction fails normally;
  an explicit receiver wrapper works. Array consumers may pass index/array to the
  saved unary function, but it invokes each stage with only its one promised input.
- Four threading forms: real runnable ->, ->>, some->, some->>; correct argument
  placement and method syntax; null/undefined stop subsequent effects while
  0/false continue. Preserve override and conditional-binding behavior.

Use native checked **and stripped**, separately staged Public and browser checked
routes for promised execution/rejection. Report unsupported modes and actual
boundaries. Existing exact-call errors must remain relevant; generic syntax or
runtime failure is not credit for an expected compile rejection. Lead owns full
history/composition, make check, publishing and citation gates, whole Book fences
and render, and pinned Deno2.7.7 DD-37 ≤122880 gzip bytes. Do not claim their work
as your own or duplicate full gates without a changed reason/ownership agreement.

## Return to CDC

Return intake/readback and actual changed paths; baseline and final commands,
exit codes, counts, raw logs/JSON and excluded/discovery witnesses; focused tests,
format/CLI/mirror/stage identities; generated JS and consumer/declaration review;
row-by-row proposed disposition SC-01–12; useful example outputs and readability
recommendation; preserved limitations/failures and substantive correction count.
Explicitly state product freeze and release of Cargo/staging. No acceptance claim
until CDC independently verifies and lead supplies committed pin/full gates.
Do not prefill close records, edit higher plans or activate the next slice.
