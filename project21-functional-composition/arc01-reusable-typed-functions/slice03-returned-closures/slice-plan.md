---
project: project21-functional-composition
arc: arc01-reusable-typed-functions
slice: slice03-returned-closures
status: closed
version: "1.1"
---

# S03 — retain a proved returned closure signature

[Arc v1.17](../arc-plan.md) · [RF-03](../ledger.md) · [Acceptance](ledger.md) ·
[Assignment](cc-prompt.md) · [Finite offset contract](../artifacts/offsets-and-scope.md)

Closed at language `6e5a551336a356f23af1d52fc05c6b9244021138` and Book
`94d727e6f87ad82788c684ef71e85337cf682655`; all six rows are independently
accepted. See [verification](cdc-verification.md), [close](closing-report.md)
and [retrospective](cdc-retrospective.md). Source/build ownership was returned
to lead; no next slice or release operation is opened by this close.

## Authority and entry state

Duncan authorized S03 after release/0.6.x at
`72d9a31c11f9f20fe49f2b92927ad72bfa254110` passed all six hosted jobs in run
51879535610. The [release receipt](../artifacts/release-72d9a31c.md) is the entry
gate. Initial source was the clean `codex/p21-a01-callbacks` worktree
`lang/.worktrees/p21-a01-callbacks`; planning is `lang/.worktrees/planning` on
`planning`. Book changes use only `.worktrees/p21-a01-book` on
`codex/p21-a01-book`, initially clean bce682b9, relative to the Lykn workspace root.

Autonomous Mode assignments remain explicit: OpenAI Sol 6.1 High CDC owns this
slice's design/prompt, direction, independent verification, disposition and
retrospective; OpenAI Luna 6 High CC implements and reports to CDC. The existing
Luna worker is reused. Lead owns Git, all full gates, committed citations,
pinned DD-37, historical/baseline probes, archiving and higher-scale composition.
CC owns task source/tests/Cargo/staging until an explicit product freeze, then
returns the shared build window. CDC uses private ignored scratch for execution.
Neither CDC nor CC may mutate Git, release/main source or shared lead outputs.

The endpoint is a locally reviewable, independently accepted S03 capability and
useful teaching. No release/push, S04, public API/library or arc acceptance is
authorized here. Existing Operator readability gates remain. Temporary browser
hard cap stays 122,880 gzip bytes. Maximum substantive corrections: five.

## Useful capability and fixed contract

A factory can promise `:returns (:function (...) ...)` using the existing type
spelling. It must prove the returned closure's argument and result signature
at its definition. A successful direct local factory call retains that proved
signature through a plain binding, an explicit exact binding and simple aliases,
including a local binding inside an ordinary function. Calls check arity and
arguments and carry result evidence through ordinary annotated results, selected
or skipped expressions and stripping. An annotation alone is not proof.

Start with a factory-local immutable finite offset:

```lisp
(func make-step :args () :returns (:function (:number) :number) :body
  (bind by 2)
  (fn (:number n) (+ n by)))
(bind step (make-step))
(bind saved step)
(console:log (step 40) (saved 3))
```

Required output is `42 5`. Repeating construction creates a new value; calling
does not reconstruct or run a different captured closure. Returning a typed
local exact slot by name is a required equivalent. Keep lexical parameter,
let and match shadows and selected effects correct.

Next retain a fixed generic capture with existing rank-one evidence:

```lisp
(func (capture A) :args (:A value) :returns (:function () :A) :body (fn () value))
(func (keep A) :args (:A fallback) :returns (:function (:A) :A) :body
  (fn (:A item) fallback))
(bind number-answer (capture 42))
(bind text-answer (capture "tea"))
(bind once (keep 42))
(console:log (number-answer) (text-answer) (once 3))
```

Required output is `42 tea 42`. The definition checks rigid A; a body returning
42 for every A or another rigid B must reject even if a convenient caller uses
numbers. Separate factory calls instantiate independently. One stored result
retains one fixed instance: aliasing or later contextual annotation cannot turn
`keep 42` into a string function. No fresh universal quantifier is introduced
at each closure call. Opaque/Any/broad function erasure supplies no precise
construction authority.

Generic definition proof and capture lifetime are separate obligations. A
returned closure can outlive mutable contents behind an abstract A. This slice
requires stable scalar number/string/boolean capture instances; reject mutable
ADT/object/alias capture instances unless existing evidence soundly proves the
full retained contract. Record any stronger accepted profile and its proof
before relying on it. Never globally preserve CallableParameter facts across
opaque effects to admit the new pure closure form. Existing native
`higher_order_rigid_guards_invalidate_abstract_values` and
`higher_order_opaque_callback_preserves_only_stable_snapshots` remain negative
and positive controls. Pair a mutable captured alias negative with scalar
success before and after an unrelated opaque effect.

## Scope and explicit boundary dispositions

Required behavior includes fixed positional direct local factories, primitive
capture and generic capture above, plain/explicit/alias uses, ordinary local
uses, wrong source/result/input/arity, genuinely unproved result, incompatible
normal return arms even when statically skipped, shadow/mutation controls and
checked/stripped/Public/browser parity. A direct computed call such as
`((make-step) "bad")` must reject using its provable target; it must not escape
the obligations by omitting the intermediate binding.

Do not widen arithmetic: unrestricted `:number by` can be Infinity, including
when one current caller passes 2. Both `adder 2` and `adder Infinity` with that
unproved precise body must remain sound failures. A runtime `Number:isFinite`
guard is not an existing static refinement rule. Keep precise guarded adder
unproved here and preserve the broad guarded factory's runtime 42/Infinity and
RangeError behavior under stripping. A new refinement rule would require a
separate lead decision. Module-level finite capture is a boundary control; do
not expand cross-function global fact flow to force it green. Report its actual
before/after behavior and separate a material dependency. Local known constants
are the required finite proof profile.

Explicit terminal `return` emitter controls remain NE-C05 evidence, distinct
from the required value-producing tail contract. No broad emitter repair or
new grammar, arbitrary arithmetic, inferred generic generalization, higher-rank
callbacks, imported/exported signature authority, widening-policy change,
composition API or library dependency is included. Preserve broad factories,
existing ADT/callback/import/effect behavior and all S02e accepted controls.

## Source-grounded implementation route

At 72d9a31c native `parametric_construction.rs` already represents
`TypeTerm::Function` and owner-qualified `CallableParameter`, resolves exact
result annotations, checks inline closures and performs callable substitution.
Reuse `collect_callable_signatures`, `check_callable_bodies`,
`check_expected_return`, `infer_inline_function`, `infer_expr`,
`check_initializer` and normal invocation. Address actual returned-function
proof/propagation and local scope rather than inserting declared signatures as
unconditional facts. Existing inline checking preserves/restores lexical flow;
new speculative proof must preserve the complete state and isolate definition
checking from execution. Body declarations are sequential and result obligations
cover every normal arm. Do not enroll unrelated generic/value forms.
Recommended: retain pure lexical rigid evidence only while validating the
returned closure against its exact result, and associate any capture stability
obligation with the proved factory result for checking at instantiation. Do not
change the general opaque-effect invalidation rule to make abstract values stable.

JS `parseAppliedFunction` currently rejects function-shaped list returns as
non-ADT applications; its body checker assumes one constructor expression.
`rigidFunction`'s `verifyForms` rejects `fn`. Extend these exact positions for
the promised function result, checking a closure with existing `inferExpression`
and normal `instantiateCall`/`checkExactFunction` machinery. Carry instantiated
function results into normal top-level and local binding facts/slot registration
for plain as well as explicit bindings and aliases. Use existing `parseType`,
substitution, `copyFactEnv`, lexical binding walkers and finite-binding metadata.
Do not hand-roll a second invocation checker or treat `new Map(env)` as complete
isolation when auxiliary WeakMaps/catalogs carry evidence. Refresh embedded
expander and verify fresh stage whenever public source changes.

Private implementation mechanics remain CC discretion; an alternative preserving
the contract is welcome with source-grounded justification. Material grammar,
proof-profile, dependency or acceptance changes return to lead before affected
edits. No implementation is accepted by similarity to this recipe.

## Proof and delivery

Existing lead fixtures before edits are under task
`target/p21-lead/s03/base/export/target/p21-lead/{factories,extra}/inputs`, with
generators `target/p21-lead/s03/{factories,extra}.lykn` and baseline logs in
`target/p21-lead/s03/base`. They distinguish the 26 original factory shapes and
22 additional witnesses; preserve originals and inspect actual outcomes, not
desired labels. Lead adds isolated finite/rigid/branch controls. Product tests
belong in existing native analysis/test homes and `test/forms/parametric-callables.test.js`.
Use actual values and relevant diagnostics; a parse error or runtime throw is
not the intended static rejection. Include with/without an unrelated generic
neighbour to detect accidental enrollment. Reuse existing four-route observer
for private captures; no new general verifier framework is needed.

Prioritize language implementation and focused tests, then useful example
`examples/surface/returned-closures.lykn`, Guide06 ID-09 and the authoring skill.
Once the compiler scope is stable, update the named Book task's
`src/part2/chapter7/4-closures.md` after the pure pattern, contrasting exact and
broad returns and linking its existing functions-as-values lesson. Preserve
existing broad/stateful examples. Read Book AGENTS and inspect chapter7
section8 before those edits. Notify lead when teaching starts or if a separate
checkpoint/scope decision is needed. Lead owns whole Book/project fence and
HTML/EPUB gates. CDC independently executes changed teaching on final bytes.

Before freeze, CC formats/checks Rust, runs meaningful focused native and JS/
browser tests, builds final CLI, refreshes embedded and stages fresh packages in
the task only. Format-before-build, then identify source patch/CLI/stage. Freeze
means stop source edits/Cargo/staging and explicitly return the build window.
Lead runs full `make check`, committed citation, pinned DD-37 and required
historical comparison; CDC independently reviews/replays. All rows remain open
until final source/citation pin and applicable gates reconcile. Human/arc gates
are not replaced by this slice's acceptance.

## Artifacts and assignment history

Durable intake/readback, change/test/accounting and failed/retried evidence serve
the review in `artifacts/cc-execution.md`; raw execution substrate uses fresh
ignored `target/p21-cc/s03` and `target/p21-cdc/s03`. Lead owns durable capsules.
All newly authored tools, fixtures, scorers, JSON processing and orchestration
must be Surface Lykn. No Python execution or other research scripting language
is permitted; existing product Rust/JS and their test homes remain appropriate.
No new reporting layer is needed. Closing report, CDC verification and
retrospective are written when evidence exists.

| Date | Prompt | Predecessor | Purpose | Status |
| --- | --- | --- | --- | --- |
| 2026-12-26 | `cc-prompt.md` | none | Initial S03 returned closure implementation and teaching | delivered; accepted with follow-ups |
| 2026-12-26 | `cc-prompt-iteration01.md` | `cc-prompt.md` | Lead debug01 evidence supplement during initial implementation: local/result/skipped/construction obligations | delivered; carried into final review |
| 2026-12-26 | `cc-prompt-iteration02.md` | `cc-prompt-iteration01.md` | Substantive correction 1: independently reproduced unrelated callback diagnostic and applied-ADT policy enrollment in preview2 | accepted at 6e5a5513/94d727e6 |

Final substantive correction count: **1**. Accepted assignment:
`cc-prompt-iteration02.md`, carrying forward the initial prompt and iteration01.
The initial debug01 evidence supplement predates a returned candidate/freeze;
initial focused green did not establish the remaining rows. Preview2's actual
unrelated admission/diagnostic regressions are counted substantively even before
freeze, rather than hidden as an unbounded initial repair loop.
Preserve issued prompts; follow-ups use the next numbered sibling prompt.
Escalate before a sixth substantive correction rather than silently renewing.

## Author readiness at issue — retained

CDC inspected live clean source/Book identities, arc v1.17, inventory and finite
contract, native callable collection/return/lambda/invocation/flow paths, JS
generic/applied/lambda/binding paths, existing product tests and current teaching.
The recipe reuses actual types/helpers and names the propagation gaps. Test
oracles force rejection of both the old unsound plain-call path and a blanket
factory ban. Finite/rigid/broad/terminal-return boundaries are resolved above;
consequential wider dependencies remain a lead decision rather than delegated
policy. Applied guidance is recorded in the prompt. Required reading is bounded
to current contracts and affected sections, leaving implementation/recovery
headroom; the CC must recover any truncation before dependent edits.

## Version history

- 2026-12-26 v1.1 — Close six rows at the committed language/Book pair after
  independent final replay, one preserved substantive correction and all lead
  full/citation/size/historical/Book gates. Retain late intake/overwritten-output
  limitations, all boundary dispositions and D-2612-FXCT for lead arc follow-up.
  The next release, S04 and Operator arc acceptance remain separate.
- 2026-12-26 v1.0 — Open S03 after exact green release CI; preserve finite
  arithmetic and rigid/fixed-instance contracts, lead gate ownership and S02e.
