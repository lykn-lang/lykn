---
project: project21-functional-composition
arc: arc01-reusable-typed-functions
slice: slice04-saved-composition-and-partials
status: closed
version: "1.2"
---

# S04 — save a scalar composition and use explicit partials

[Project](../../project-plan.md) · [Arc](../arc-plan.md) ·
[FP-03](../../ledger.md) · [Design §§1–2](../../artifacts/design.md) ·
[Acceptance](ledger.md) · [Assignment](cc-prompt.md)

Closed locally at language `ab1706abdd3a8cd8ba32b1c606db06c8a06ba738` and Book
`bf316209b6f28d79e959cf0849319338074c300b`. All twelve rows are independently
accepted; see [verification](cdc-verification.md), [close](closing-report.md),
[retrospective](cdc-retrospective.md) and [lead receipt](../artifacts/s04-composition.md).
Source/build ownership is returned to lead. No next slice, API, release or
publication action is opened by this close.

## Authority, entry and endpoint

Duncan authorized S04 after exact language `6e5a551336a356f23af1d52fc05c6b9244021138`
and Book `94d727e6f87ad82788c684ef71e85337cf682655` passed hosted CI. Source is
`lang/.worktrees/p21-a01-callbacks`, branch `codex/p21-a01-callbacks`, at the
language pin; Book is `.worktrees/p21-a01-book`, branch `codex/p21-a01-book`,
at the Book pin. Both were clean at intake. Planning is
`lang/.worktrees/planning` on `planning`. Paths are relative to the Lykn workspace.

Autonomous Mode remains OpenAI Sol 6.1 High CDC directing OpenAI Luna 6 High
CC. CDC owns this slice's plan, prompts, direction, independent review,
disposition and retrospective. Lead owns Git, full gates, committed citations,
DD-37, baseline/historical probes, archive and higher-scale planning/composition.
After dispatch, CC owns task source, tests, focused Cargo and staging until
explicit freeze, then returns the shared build window to lead. CDC executes
only in separate ignored scratch. Neither CDC nor CC may mutate Git or write
release/main source, shared lead evidence or another contributor's build.

Lead approved intake and supplied planning `f0d7dffd`; CDC explicitly dispatched
the initial assignment on 2026-12-26. CC completed the five preserved follow-ups
named below; no product work remains active.
Maximum substantive corrections:
five; preserve each actual correction, its failures and distinct prompt. The
endpoint is a locally usable, independently reviewed S04 candidate with useful
teaching and a readability recommendation. S04 independent acceptance is complete;
integration, publication, Arc01 closure and public API decisions remain separate.

## Useful result and binding design

Threading transforms a value now. Saving a function requires a closure or a
first-class helper that returns one. Compare actual Surface source for both:

```lisp
(func (pipe A B C)
  :args ((:function (:A) :B) first (:function (:B) :C) second)
  :returns (:function (:A) :C)
  :body (fn (:A value) (second (first value))))
(bind (:function (:number) :number) add-two (fn (:number n) (+ n 2)))
(bind (:function (:number) :number) twice (fn (:number n) (* n 2)))
(bind saved (pipe add-two twice))
(bind (:function (:number) :number) explicit
  (fn (:number n) (-> n (add-two) (twice))))
```

The helper spelling is local lesson source, not a new public API. Its rank-one
A→B→C proof is rigid at definition, with one fixed scalar instance per stored
result. Exact local typed slots and direct `fn` stages are the promised inputs;
plain untyped lambda bindings and general named-stage enrollment are not added.
At inputs 3 and 8 the two saved alternatives return 10 and 20; reversing stages
returns 8 and 18. A second consumer is number→string→boolean: `String` followed
by direct equality with `"42"`; inputs 42 and 3 return true and false. Nest the
binary helper for a further stage. Bad joins, wrong arguments/results/arity,
rigid reversal, erasure and skipped bad calls reject on all four routes,
including native stripping. Preserve S03's fixed-instance and lifetime rules.

Evaluate the two stage-producing expressions once in written order, without
running either stage during construction. Calling twice runs first then second
once per call, with fresh input and the same captured function values. A
`do` prefix producing a direct `fn` already supplies this evidence. Use method
`log:push` for observation and a local named throwing function in statement
prefixes. Preserve argument evaluation, original thrown identity and suppression
of later stages after failure. Do not inject a receiver, forward array index or
array arguments to stages, catch, await, fuse or reconstruct on each call.

### Two approved, narrow proof additions

Lead approved these additions after 24×4 stage probes and scalar/throw controls
in task `target/p21-lead/s04/base`. Existing local rank-one composition works;
the natural exact `twice` and boolean stage currently lack result evidence.

1. In the existing precise callable proof context, prove `(* value literal)`
   and `(* literal value)` only when the literal is syntactically numeric,
   **its parsed/emitted numeric value is finite, nonzero and has absolute value
   at most 9,007,199,254,740,991**, and the other
   expression has existing number evidence. Preserve written operand checking
   and effect order. Zero, negative zero, underflow-to-zero literals, infinity,
   unknown/opaque operands, oversized literals, wrong operators/arity and arbitrary
   factors do not gain proof. A source spelling that rounds to zero is zero for this rule.
   Do not generalize finite-binding metadata into nonzero authority. Finite
   underflow of a valid multiplication result to zero is a valid number;
   multiplication of infinity by a finite nonzero literal remains non-NaN.
   Lead's D-2611-NUMI native integral-emission clamp and D-2612-LNUM exponent
   spelling/emission discoveries remain upstream boundaries; the bounded common
   literal profile avoids relying on them. Prove common decimal spellings, not
   source-text nonzeroness; do not use exponent underflow sentinels as parity proof.
2. Prove the result of the actual builtin `=` with exactly two operands only
   when existing inference proves both operands have the same primitive
   number/string/boolean type. Infer/check the operands normally in source
   order, including nested invalid exact calls and invalidation. Do not add
   predicate refinement or establish operand types from the equality itself.
   Honor lexical head binding, parameter/let/match shadowing and macro override.
   Unknown, mixed, opaque or malformed expressions supply no new precise fact.

Lead's correction02 decision makes native String/template proof uniform inside
precise callbacks (`inferring_callable_argument`), matching Public: infer every
operand/part normally and require proved number/string/boolean/bigint. This
intentionally rejects prior native-only exact Any/opaque/unproved wrappers; pair
each disclosed diagnostic delta with scalar/known-call success. Preserve ordinary
untyped forms and the old non-callback/direct rigid-template boundary. No new
equality-only state flag or unrelated coercion/invocation inference. Report any
legitimate historical exact-example change immediately. The preserved
[correction02](cc-prompt-iteration02.md) carries the reproduced evidence and recipe.

Use existing compiler inference and lexical metadata, not text matching or a
new evaluator. Ordinary untyped operations retain their existing behavior;
missing precise proof is not a new universal ban. No grammar change: native
currently accepts some exponent spellings the JS reader treats as atoms.
Use common decimal spellings for the required parity controls. Preserve that
reader boundary rather than widening it here.

## Implementation and delivery homes

Recommended route: extend the existing native `infer_expr` builtin cases in
`crates/lykn-lang/src/analysis/parametric_construction.rs` and JS
`inferExpression` primitive cases in `packages/lang/expander-core.js`, beside
the finite `+`/`-` proof. Reuse exact invocation/operand inference and name
resolution. Add focused native tests there and paired Public/browser tests in
`test/forms/parametric-callables.test.js` (or the existing adjacent test home
if that keeps the contract clearer). Refresh the embedded compiler through
the existing target; no handwritten mirror or broader emitter change.

Deliver `examples/surface/saved-composition.lykn` and useful explicit partial
application teaching in that lesson or a small adjacent runnable example.
Repair `examples/surface/threading.lykn`: supply its actual inputs/helpers,
replace undefined string helpers, and show four working threading forms.
Keep its useful `if-let`/`when-let` content. Use explicit imported `consl` in
ordinary lessons. Show fixed inputs once versus calls in the body each time,
argument positions, a live cell versus a primitive snapshot, lexical shadows,
zero/false, receiver-preserving wrappers versus extracted method loss, and
existing multi-clause/arity behavior. Broad host interop examples are behavioral
controls, not authority to erase exact composer contracts.

Repair Guide06 ID-25–27, and assess ID-06/08/10/18/19 and summary cross-links;
lead additionally authorized the closely related Guide00 thread-last/nil-safe
summary sections, including the undefined data-last helpers cited by D-2607-K9RT;
leave unrelated Guide00 content intact. This addition is in iteration01.
repair the skill's Threading Macros section and relevant partial/discard wording.
The recommendation must compare the saved explicit closure with the actual local
helper and immediate threading source. Retain working typed closure/factory and
ADT teaching. Do not claim a package or helper is already built in.

Book authoring uses only the existing Book task. Assess chapter7 closures,
higher-order and receiver guidance and chapter13 threading/nil-safe sections.
Repair the misleading immediate/saved distinction and thread-last method-chain
example in chapter13/4, and provide locally understandable runnable examples,
including nil-safe behavior in chapter13/5. Keep `lisp` fence tags and the
source-first Lykn CLI workflow. Notify lead of any material teaching scope change.

## Preserved boundaries

No new API, package, import authority, type grammar, holes, automatic currying,
missing-argument overload, async/effect system, predicate refinement or general
arithmetic. `_` remains discard, never an argument placeholder. S03 stable
scalar capture and opaque/mutable invalidation remain intact. D-2612-FXCT
ordinary factory forwarding and mutation during factory construction remain
separate unless a required local consumer exposes a genuine in-scope blocker;
report the smallest case before dependent expansion. Lead owns the separate
conditional-arrow emission finding: a terminal `?` with throw can emit invalid
native stripped `n => if (...)`. Working prefix throw specimens are available;
do not silently repair or credit the ternary specimen as success.

## Verification, evidence and closure

Preserve a before-state and a distinct directory for each candidate relied on
for review under task `target/p21-cc/s04` and `target/p21-cdc/s04`. Do not overwrite
relied-upon JSON/program outputs. Durable support defaults to this slice's
`artifacts/`; lead archives the useful ignored evidence and supplies links.
No new reporting framework is required. All new tooling, fixture generation,
orchestration, JSON and scoring logic is Surface Lykn; no Python execution or
other scripting-language substitute is permitted. Direct CLI/Git reads and
simple filesystem lifecycle remain allowed.

CC completes the prompt's bounded required reads and records recovered truncation
and a contract readback before dependent edits. This implements the
[S03 retrospective](../slice03-returned-closures/cdc-retrospective.md), together
with durable-before-dispatch corrections and distinct candidate outputs.

Focused checks must distinguish old failure from the intended result, and pair
every new proof with invalid, shadow and effect controls. CDC independently
replays the useful examples and discriminating acceptance population on private
copies of the final native CLI and separately staged Public/browser entrypoints.
Native checked and stripped plus Public/browser checked are required; report
unsupported modes. Inspect emitted JS, exact diagnostics/source order, formatter
and declarations/consumer behavior. Lead owns full `make check`, committed
citations, historical comparisons, publishing gates, whole Book/fences/rendering
and pinned Deno 2.7.7 DD-37 against the unchanged 122,880 gzip-byte cap.

Freeze only after focused behavior, formatting, fresh executable/mirror/staging
identity and regression tests are stable; explicitly return Cargo/staging to
lead. Closing rows require independent proof and lead's committed citation/pin
and full-gate receipt. Write the closing report, CDC verification and retrospective
then, without prefilled success. Readability and public API recommendation go to
Duncan; no S05/Arc02/release advancement is implied.

## Author readiness and assignment history

CDC inspected the accepted source's finite arithmetic/invocation cases, native
and JS numeric readers/emission, existing returned-callable and threading tests,
Guide06/skill and affected Book threading chapters, parent plans/design/FP-03,
S03 retrospective and lead's stage/scalar/throw specimens. Narrow proofs and
working throw approach were approved by lead. The source recipe, observables,
domain applications and bounded intake are in the prompt. Lead approved intake;
the reviewed open set was committed at `f0d7dffd` and CDC dispatched the preserved
prompt on 2026-12-26 after lead's explicit instruction. Required reading is an execution
obligation, not a claim of comprehension or independent acceptance.

| Assignment | Date | Predecessor | Reason | Disposition |
| --- | --- | --- | --- | --- |
| `cc-prompt.md` | 2026-12-26 | S03 closed | Initial S04 implementation and teaching | Completed through five preserved refinements; no acceptance of the rejected first draft is inferred |
| `cc-prompt-iteration01.md` | 2026-12-26 | cc-prompt.md | Narrow new native generic context; lead-authorized Guide00 adjacent summary | Accepted in final candidate; first native admission failure retained |
| `cc-prompt-iteration02.md` | 2026-12-26 | iteration01 | Uniform precise native String/template operand proof; intentional native-only deltas; partial name repair evidence | Accepted; before/failure/after and deliberate diagnostic changes retained |
| `cc-prompt-iteration03.md` | 2026-12-26 | iteration02 | Observable binary data-last placement and qualified threading/receiver teaching | Accepted; exact outputs and source comparison verified |
| `cc-prompt-iteration04.md` | 2026-12-26 | iteration03 | Full gate lesson lint shadow: comparison name/output only, retain scope controls | Accepted at 154f9fca; original lint failure and two-file delta retained |
| `cc-prompt-iteration05.md` | 2026-12-26 | iteration04 | Obsolete * n 1 rejection in contextual callback contract test | Accepted at ab1706ab; old red, new green and repeated full gates retained |

Substantive corrections used: **5 / 5**. No assignment remains active. The last
assignment was **cc-prompt-iteration05.md**, independently accepted at ab1706ab
after the repeated full gates. CLI/staged compiler and Book stayed frozen across
the test-only delta. The sealed arc-owned composition packet is the lead-authorized
durable archive for ignored scratch; its digest is recorded in the verification.

## Version history

- 2026-12-26 v1.2 — Close SC-01–12 at ab1706ab / bf316209 after all five corrections,
  independent replay, repeated full gates and sealed archive; preserve separate
  API/readability and higher-scale authority.
- 2026-12-26 v1.1 — Record dispatch and corrections01–03: narrow callback-only
  builtin proof, lead-authorized uniform native String/template primitive proof
  with disclosed prior native-only diagnostics, and observable threading teaching.
- 2026-12-26 v1.0 — Prepare the bounded S04 open set after exact green release CI;
  lead approved intake; activate on explicit CDC dispatch after planning commit.
