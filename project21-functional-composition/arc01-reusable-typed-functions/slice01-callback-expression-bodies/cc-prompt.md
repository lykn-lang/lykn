# CC assignment — Project21 Arc01 S01 callback expression bodies

You are the explicitly selected OpenAI Luna 6 High CC. CDC is the independently
selected Sol 6.1 High context. Duncan authorized Autonomous Mode through Arc01;
this assignment is **S01 only**. Implement the single D-2612-AROB repair and
regression tests. Report to CDC. Your implementation is proposed-done until CDC
reviews it. The lead owns all Git mutations and integrated gates.

## Source, paths and authority

Work only in `/Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks`, branch
`codex/p21-a01-callbacks`, starting HEAD
`c69dbae38678bd0ebf096cb9f0315c5c1e65827d`. Recheck identity and status before
edits. Source was clean at intake. Planning is the sibling `planning` worktree
on branch `planning`, with lead-owned Project21 parent edits already present.

Permitted source mutations:

- `crates/lykn-lang/src/codegen/emit.rs` (the arrow boundary and focused tests);
- `crates/lykn-lang/src/codegen/format.rs` (small private writer support/tests);
- `crates/lykn-lang/src/codegen/mod.rs` only for focused host-lowering tests;
- one focused Rust integration test file
  `crates/lykn-lang/tests/callback_expression_bodies.rs`;
- a focused Lykn regression file `test/forms/callback-expression-bodies_test.lykn`
  and, if needed, its fixture(s) under `test/fixtures/callback-expression-bodies/`.

You may write only the named planning evidence file
`project21-functional-composition/arc01-reusable-typed-functions/slice01-callback-expression-bodies/artifacts/cc-execution.md`
in `/Users/oubiwann/lab/lykn/lang/.worktrees/planning`. Do not edit the prompt,
plans, ledgers or closing/review records. Keep generated output and scratch in
source `target/p21-cc/`. CDC uses separate `target/p21-cdc/`.

No Git mutations: no add, commit, switch, restore, clean, reset, worktree changes,
merge, rebase or push. No remote CI or external action. No `make clean`, `make
check`, or targets which clean/build the staged substrate. The lead owns full
checks and committed citation checks. Book `/Users/oubiwann/lab/lykn/book` main
`34fc767` is read-only. Other source/planning worktrees are read-only.

**Research tooling policy:** all newly authored helper, script, orchestration,
validator, evidence-processing, JSON and command-construction logic must be
Lykn. Do not author it in Python, Ruby, Fennel, handwritten JavaScript/Node or
shell logic. No Python execution is permitted; no temporary parity exception
exists. Native shell/CLI is allowed only for direct invocation and simple
filesystem lifecycle. Rust product compiler and regression tests are allowed;
do not disguise helper tooling as a Rust product test. Use existing Deno/CLI
commands for generated output. Do not add Node/npm dependencies or bypass flags.
After a sandbox error retry with `sandbox_permissions: require_escalated` and a
specific justification; retain the failed attempt.

## Required-reading manifest and intake

Use bounded reads and recover truncated text. Record source state, each loaded
extent, conditional triggers and a source-cited contract readback in
`artifacts/cc-execution.md` **before dependent edits**, then proceed without a
new approval pause once coherent. Receipts alone are not comprehension.

Required-full, in order:

1. This prompt, `slice-plan.md` and `ledger.md` beside it (current uncommitted
   S01 planning; these define your assignment and acceptance).
2. Source `AGENTS.md` at the initial source pin (repository rules, ownership and
   Lykn-only helper policy).
3. `collaboration-framework` 3.2.0 `SKILL.md` from the installed skill catalog;
   use its CC intake contract and Autonomous Mode boundaries. Resolve installed
   skills through the current catalog; do not invent personal symlinks/paths.
4. Installed `rust-guidelines` `SKILL.md` and installed `testing` `SKILL.md`, plus
   testing `guides/01-testing-discipline.md` (product Rust and behavioral proof).

Required-section:

- Parent `arc-plan.md`: Assignment and increment 1; parent arc ledger RF-01 and
  RF-05; project `project-plan.md`: Definition of done and Workflow; project
  ledger FP-01 and relevant FP-06/07. These retain the cross-route/human gates
  while isolating later typing/composition work.
- Project `artifacts/design.md`: sections 1 and 2; `artifacts/inventory.md`:
  Scope and decision, Execution and interpretation, Replay, plus the
  collection-folds/object-one/object-two row and pinned source identity. These
  identify the original failures and the future work you must not implement.
- Planning `backlog/discoveries.md`, complete D-2612-AROB section through its
  2026-12-23 extension. Preserve original observations as history.
- Installed framework `knowledge/engineering-methods/guides/07-implementation-prompt-authoring.md`:
  Required reading and CC intake; framework methodology Roles and Shared
  Invariants, Two-Contributor Workflow and Autonomous Mode. The assignment
  already resolves model choice; do not request it again.
- Rust `guides/11-anti-patterns.md`: AP-08, AP-09, AP-12, AP-18 and Critical
  Reminders for AI; `guides/04-ownership-borrowing.md`: OB-06. Apply the
  allocation, borrow/state and error propagation rules concretely here.
- Testing `guides/03-validation-gates.md`: Proportionate Proof, Execution
  substrate and observation populations, Gate Evidence.
- Source `docs/philosophy.md`: Preamble and The three principles; source
  `skills/lykn/SKILL.md`: Before You Do Anything, Functions, Deno Runtime &
  Testing and Kernel vs Surface. Source `docs/guides/06-functions-closures.md`:
  ID-02: `fn` for Callbacks and Inline Functions (lines 199–230 at the pin). Check
  relevant anonymous/object/async guidance for impact, not later threading work.
- Source `crates/lykn-lang/src/codegen/emit.rs`: expression/statement dispatch,
  `emit_arrow`, `emit_async`, object/member/conditional/default/sequence writers
  and arrow tests; `codegen/format.rs` in full. Public
  `packages/lang/compiler.js` arrow handler and async wrapper. Existing
  `crates/lykn-lang/tests/remaining_discard_bindings.rs` compile/runtime helpers,
  `packages/testing/helpers.js` compile helpers/normalizer policy, and
  `examples/surface/collection-folds.lykn` in full. These are implementation
  baseline and real consumer, not editable helper homes.

Conditional before authoring Lykn tests/helpers: read source
`docs/guides/09-anti-patterns.md` and relevant testing sections of
`docs/guides/16-testing.md`; read the full functions section needed by each
fixture. Conditional before touching JS production code: stop and ask CDC
with source-grounded reason, then load javascript-deno-guidelines if authorized.
No JS change is currently expected or allowed. Reference-only: Book chapters
7/10/13/14/16/19/21 and remaining inventory cases for later-slice context.

No structured-data query population is assigned to CC. The lead owns the
36-case replay. Do not call reading a prose table a full semantic data query.

## Binding behavior and worked implementation recommendation

**Binding:** a single expression after a native arrow must remain an expression
when its *emitted initial token* is `{`, regardless of outer S-expression head.
Return objects for empty, one- and two-field cases; cover sync/async, nesting,
stripping, and contextual ambiguous starts. Preserve actual explicit blocks,
multi-statement bodies, lexical form-head distinction, ordinary expression
formatting, evaluation order, single evaluation and host lowering.

The current `emit_arrow` special-cases a real `(block ...)` with `as_form_head`
and otherwise directly calls `emit_expr(..., 0)`. Object output starts `{`, so
one property becomes a label and returns undefined; multiple fields can fail
to parse. Merely matching the `object` head misses `(get (object ...) key)`,
object-led binary/conditional/default expression shapes and other forwarded
starts. Wrapping all arrows would unnecessarily rewrite normal expressions.

**Recommended:** keep the real-block branch unchanged. At the single-expression
branch record the existing writer output position, call `emit_expr` exactly
once on that **same** `JsWriter`, inspect only the newly emitted leading token,
and group the complete emitted body if it starts with `{`. A small
`pub(crate)` or private writer operation can encapsulate its buffer position and
insertion, or another single-writer shape can preserve the same contract. Keep
the marker a valid UTF-8 byte boundary. Account for nested arrows and writer
indentation; grouping must not steal or duplicate a closing delimiter. No
second AST traversal or detached writer is necessary.

Do not emit once to inspect and again to render. `take_invocation` consumes
address-keyed requests and errors if consumed twice; host references and module
specifier resolution also belong to the actual writer. A fresh writer loses
that state. Node clones can invalidate address identity. Keep `Result`
propagation with `?`, no new panic or unsafe code. Local discretion: helper
names and the smallest test arrangement preserving these decisions. Explain any
contract-preserving alternative on return. Stop for API/scope changes.

Public/browser build AST `ArrowFunctionExpression` and astring handles their
object body. Preserve their behavior with tests; do not manufacture a matching
production edit. No grammar/reader change is needed. No new runtime or public
API, no whole-emitter precedence redesign, no callable type/generalization or
composition implementation, no Option/Result change.

Applied guidance: OB-06/AP-12/AP-18 support retaining the actual writer/AST
identity rather than cloning state; AP-08 supports inspecting the existing
buffer rather than allocating and compiling twice; AP-09 preserves fallible
propagation. Testing discipline requires actual returned values and parse
execution; Proportionate Proof favors existing test entrypoints over a new
general harness. These are scoped applications, not new project policy.

## Ordered work and falsifiable oracles

1. Complete intake/readback and confirm the baseline. Add focused tests before
   the repair and capture the one-field silent failure and multi-field parse
   failure. Keep all failures, including fixture or command mistakes, in the
   execution record. Do not temporarily mutate production source back and forth.
2. Implement the arrow boundary/writer support only. Add unit coverage for
   direct objects and forwarded starts plus unchanged normal expressions and
   real blocks. Contextual `default` must be tested via raw codegen where it is
   meaningful; do not invent new admitted surface syntax. Test bound `object`
   and `block` heads as calls, using NameRes when constructing kernel unit tests.
3. Execute product integration tests through native pipeline with assertions
   enabled and stripped. Include zero-arg/typed/`:any` callbacks, nested
   returned arrows, async arrows and a callback inside an object. Use Lykn source
   fixtures, Rust product tests may invoke existing Deno runtime directly.
   Do not add handwritten JavaScript helper programs.
4. Verify Public/browser checked parity through a focused Lykn test or existing
   test machinery; any newly needed orchestration is authored in Lykn. Native
   tests and output-string assertions alone do not establish those routes.
5. Re-run the shipped collection-folds consumer including native stripped.
   Inspect generated JS manually and check teaching impact. Do not edit Book.
   Report whether Guide 06/skill/Book teach a different contract after this
   repair; a justified no-op is appropriate for restored intended behavior.
6. Run focused Cargo tests and formatting/checks suitable for changed paths.
   Do not run `make check` or clean/build targets; tell CDC when source is stable
   so the lead can run the full gate, commit and cited-path gate and replay.

Required concrete outcomes (derive the source setup, not expected values from
the new implementation): empty object serializes `{}`; one-field object is
`{"value":7}`; two-field is `{"left":7,"right":9}`. Nested closure returns
the selected inner object on invocation; async variants resolve the same value.
An object receiver `(get (obj :value 7) "value")` returns 7 rather than a parse
error. Use object-led binary/conditional forms to distinguish wrapper-head
patches. A raw default-start shape checks grouping at the codegen boundary.
An explicit block returning 7 and a multi-expression callback ending in 9 must
still return those values. A normal `x => x` stays normal. Bound form heads stay
ordinary calls. Host invocations inside arrow bodies are consumed once and
references/resolver behavior remains correct. The shipped fold must emit exact
JSON `{"range":[-2,9],"single":[7,7],"empty":null,"date":"240207"}`.

These tests reject direct-head-only fixes, unconditional parentheses, accidental
block wrapping, detached lookahead writers and syntax-only false confidence.
Do not normalize away semantic output or broaden existing normalizers.

## Return and stop contract

Keep `artifacts/cc-execution.md` append-preserving: intake/readback, changed paths,
implementation rationale, per-CB-row proposed disposition, commands/exits and
actual selected denominators, baseline and intermediate failures, generated JS
review, warnings, unrun checks and teaching impact. Record the exact current
source HEAD plus dirty paths; the lead will supply the final commit. Do not
mark ledgers done or claim independent review/full gates.

Tell CDC promptly when your readback is complete, when a material uncertainty
appears, and when the candidate is ready. Stop at S01 proposed-done or escalate
an actual blocker. Do not advance to S02. CDC independently inspects and
validates; later corrections receive preserved numbered prompts, maximum five.
