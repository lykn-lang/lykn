# CC initial assignment — Project12 Arc01 S02 try guard roles

Execute this preserved initial assignment, then return paired local candidates
to CDC for independent review. Current assignment is `cc-prompt.md` in this
slice; refinement passes0/5. Full design/readiness and eight criteria are in
the sibling `slice-plan.md` and `ledger.md`, required-full.

## Authority and stable inputs

Duncan authorized the whole Arc01 uninterrupted Autonomous execution, including
local commits/corrections/review/closure/retrospectives, explicitly selecting
OpenAI CDC `gpt-6.1-sol` high and CC **`gpt-6-luna` high**. You are the selected
CC; acknowledge that configuration. No substitutions. Two contributors, CDC
designs and independently reviews your implementation; root is transport only.
Your assignment is S02 only. No merge, rebase, cherry-pick, push, hosted CI,
external messages, publication or release; no opening S03/Arc02 yourself.

Source `/private/tmp/lykn-p12-a01-source`, `codex/p12-a01-source`, accepted
S01 HEAD `dd3f45adb0c14695615571458ae610fe627db12f`. Book
`/private/tmp/lykn-p12-a01-book`, `codex/p12-a01-book`, accepted S01 HEAD
`222035bfb4ac32485006fb6c10ef4139932e0606`. Both clean and now exclusively
yours for mutation/index/build ownership until explicit return. Revalidate
worktree lists, branch/HEAD/status; serialize mutable generation and recursive
checks. Release homes, Book main and other task worktrees are protected.
Planning is `/Users/oubiwann/lab/lykn/lang/.worktrees/planning`, branch planning,
project `project12-language-workflow-hardening`; S01 close commit `2cab2701`.
CDC owns planning. You may write only S02 `artifacts/cc-evidence.md` and eventual
`closing-report.md`; leave them uncommitted and ledger status to CDC. Preserve
unrelated concurrent Project09 planning work.

**Binding tooling policy:** authored helper, script, validator, JSON,
evidence-processing, orchestration and command-construction logic MUST be Lykn.
No Python execution is permitted; no temporary parity exception is authorized.
No npm/Node executable or Elixir. Contributor compiler Rust/JavaScript edits,
Cargo/Deno/Make and native CLI/simple filesystem lifecycle operations are
allowed. No generated JS/maps editing, automatic snapshot acceptance,
allow-dirty/force/no-verify/unsafe/skip-checks or implicit extra Deno grants.
Generated outputs stay in ignored `target/` paths. Existing tracked embedded
source mirrors are exact delivery inputs; refresh only if maintained JS changes.

## Required-reading manifest and intake

Before dependent edits, load required text fully into your own context, recover
truncation with contiguous bounded reads, and record actual ranges/source states,
queries, conditional coverage and gaps in `artifacts/cc-evidence.md`. Then write
a concise source-cited contract readback: actual statement/result roles, nested
consumed negatives, error/effect/finalizer preservation, route parity, paired
Book, authority and gates. A file list/heading checklist is insufficient. Resolve
missing/conflicting binding material with CDC, then execute under existing
authority without a new permission question.

Installed skill root is `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills`.
Resolve named catalog skills there; do not recreate paths/install skills.

| Order/category | Required extent and purpose |
| --- | --- |
| 1 Required-full | This prompt; sibling plan/ledger; both task repos' AGENTS; parent arc-plan.md: exact current contract/ownership |
| 2 Required-section | Project plan “Active Arc01 execution authority”, “Lykn Book delivery for every change”, “Verification, integration and exit criteria”; S01 cdc-verification.md final “Factual refinement for S02” and cdc-retrospective.md full: authority and concrete source/teaching follow-through |
| 3 Required-full | collaboration-framework, work-verification, testing, rust-guidelines, javascript-deno-guidelines SKILL.md; task source skills/lykn/SKILL.md |
| 4 Required-section | engineering-methods/guides/01-engineering-methodology.md “Roles and Shared Invariants” and complete “Autonomous Mode”; guide07 “Required reading and CC intake”; work-verification guides01/02 full; testing guides01/03 full: independent evidence/intake/real gates |
| 5 Required-section | Rust guide11 AP-02/05/06/09/12/18 and summary; JS guide09 ID-01–03, guide03 ID-01–04, Deno guide12-02 ID-01–04; source philosophy preamble/three principles/contributor implications; source guide09 ID-01–04 and guide16 ID-01–04/12–14: actual domain and Lykn tests |
| 6 Required-section | Native classifier/forms.rs `walk_no_else_if_expression`, `walk_do_args`, `walk_func_clause_items`, `walk_function_body`, existing no-else tests; semantic_roles.rs `ExprUse`, `BodyPolicy`, `sequence_use`, `function_body_use`, `normalized_child_role`; emitter/forms.rs `emit_expr_inner_mode`, `emit_kernel_root`, `emit_direct_try_children`, `emit_kernel_children`, `emit_direct_tail`, `emit_tail_try_function_body`: all complete symbols plus needed definitions |
| 7 Required-section | Public expander-core.js `expandTryStatement`, `expandTryResult`, `expandResultClause`, `expandChildrenTail`, `expandDeferredExitBody`; classifier.js `mayHaveTailTry`/deferred hooks; full existing test/forms/abrupt-tail_test.lykn, tail-try_test.lykn, try-catch_test.lykn and abrupt runtime fixture; native compile_validation_parity.rs invalid cases; existing anonymous-body tests located by source query |
| 8 Required-data | Full retained planning backlog/full-stack-2026-12-16/repros/compiler/minimal-guard-in-try.lykn; query all calls of native try emit helpers and affected public routes, inspect complete result list; exact S01 target/p12-a01/book-controls/function-original.lykn as the additional statement-catch witness: queries/counts/exclusions recorded |
| 9 Required-full | Six Book files: src/part2/chapter9/5-exceptions.md; src/part2/chapter6/5-conditional.md; src/part7/chapter33/2-classifier.md; src/part2/chapter7/1-func.md; src/part2/chapter8/5-strip-assertions.md; src/part7/chapter33/4-three-phases.md; Book Makefile/book.toml: paired reader outcomes and formats |
| 10 Required-section | Source Makefile fresh-artifacts/check/lint/test/docs/citation/publishing targets and project.json full; macro_dependencies.rs complete M6 cold embedded payload test; source embedded.rs cache/materialization; project-management guide04 before close |
| Conditional | Newly encountered binding dependencies before the affected step; iteration preservation rules if CDC issues another prompt. Historical broader research is reference-only and grants no investigation scope. |

## Binding behavior and implementation recipe

The original retained `guard-in-try` function must run unchanged: true returns
true, false throws inside protected body and catches to false. Guard predicates,
selected branch effects and finally cleanup run once in source order. Non-tail
try/catch guards are statements; function-result body/catch final values inherit
their actual result role; finally is always cleanup statements. A top-level
statement try's terminal catch guard is also a statement. A consumed no-else if
still rejects, especially `(bind value (if true 7))` **inside a try body**.
Do not mark arbitrary descendants Statement, add else workarounds to the subject
fixture, remove annotations or admit arbitrary expression try.

1. Reproduce the original native guard rejection and S01's top-level catch
   witness with this baseline; distinguish public behavior. S01 independently
   established the latter failure. Its CC called that catch tail “consumed”
   provisionally; CDC corrected the interpretation. Preserve both histories;
   this repair owns the exact existing try/catch/finally role contract.
2. Native classifier/forms.rs: introduce a private try grammar adapter or an
   equivalently clear existing-helper composition. Split protected body from
   structural catch/finally clauses. Reuse `sequence_use` for protected and
   catch executable sequences: prefixes Statement, final element inherits
   incoming Tail/Value only where actually consumed; overall Statement stays
   Statement. Finally executable sequence is Statement. Catch binder is a
   structural slot; retain pattern value/default checks from existing grammar
   where applicable. Cover relevant `kernel:try` normalization and keep bound
   heads as calls. Maintain malformed-clause diagnostics/no panic and nested
   bind/call operand Value roles. Add discriminating native unit tests to the
   existing validation block rather than creating another walker framework.
3. Native emitter/forms.rs: reuse `emit_direct_try_children` for ordinary
   Statement-context try as well as existing direct-return-region Statement
   try, at `emit_expr_inner_mode` and `emit_kernel_root` entrypoints. Rename
   the private helper if clearer. Do **not** turn on direct_return_region to
   obtain this behavior: preserve callers' state, and leave result-tail try
   completion/checked-exit machinery intact. Catch/finally children need their
   grammar-owned Statement roles instead of generic catch Value children.
   Confirm nested statements, catch binding/defaults and malformed clauses
   remain correct. Avoid global normalized-child-role changes that leak into
   unrelated syntax if the grammar adapter suffices.
4. Inspect actual public classifier/expander behavior. Existing
   `expandTryStatement`/`expandTryResult` already split sequences and may need
   no production edit; record that source-grounded result and prove runtime
   parity. If a bounded defect remains, fix its owning role adapter without
   changing unrelated semantics. Refresh exact embedded mirrors only for
   changed public source files, rebuild bin/packages, and test actual cold
   materialized output rather than trusting a version-labelled cache.
5. Extend the existing Lykn runtime harness with a focused guard fixture (or
   its genuinely appropriate existing fixture). Reuse `run-command` in
   abrupt-tail_test.lykn if useful; no handwritten JS verification helper.
   Assert exact true/false values and an explicit trace, not only cross-route
   equality. Include non-tail catch guard plus following catch value, finally
   guard plus following cleanup effect, top-level terminal catch/finally
   statements, nested consumed-if rejection, accepted normal final values,
   malformed clause/no panic, default/stripped and relevant kernel escape.
   Execute the same fixture through native/public/browser/JSON/cold embedded;
   preserve S01 assertions and tail-try/anonymous-body regression suites.
6. Book: teach the guard/value distinction in exceptions, conditional and
   classifier pages with a complete positive original-style example and an
   honest `lisp,compile-fail` consumed-if example where appropriate. Show why a
   non-tail guard has no else but a consumed value needs both alternatives.
   Revisit the four S01 explicit-undefined catch alternatives in functions,
   strip, exceptions and phases: now use correct statement guards and run
   them natively. These overlap to six unique files. Retain S01's Error,
   match, strip and checked-exit lessons and useful existing examples. No
   unrelated conditional rewrites or Chapter39. Update relevant source guide
   only if its existing teaching needs the corrected contract.

Private helper names/test arrangement are local discretion. Statement/result
roles, rejection behavior, effects, finalizer/check order and scope are binding.
Applied Rust AP-02/06 favor borrowed AST slices/private invariants; explicit
role matches fit AP-05's multi-arm exception. JS Error ID-01/04 requires actual
Error identity here, without a new wrapper. Testing Proportionate Proof rejects
new validation products when existing real routes establish this contract.
No new resource, concurrency, dependency or public API design is needed.

## Required gates and environment

Candidate own `bin/lykn` must be rebuilt fresh (`make fresh-artifacts`) with
built packages; never use installed baseline bytes for candidate proof. Deno
2.9.6 directory `/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime` and
candidate bin precede installed Cargo/system paths; expose no npm/Node executable.
Standard DENO_DIR is `/Users/oubiwann/Library/Caches/deno`; use owned fresh XDG
homes under target for embedded observations. Preserve actual configuration.

- Focused native classifier/emitter and real CLI tests; original two-branch
  guard runtime, exact effects, nested consumed negatives, S01/tail-try and
  anonymous-body suites; all maintained affected routes including cold
  embedded. Report actual selected tests and fixture/route populations, even
  when several assertions share one test case. Raw Deno, if needed, uses
  `deno test --config project.json -A test/<actual selection>`.
- Full **`make check`**, including docs, is mandatory; no extra duplicate
  test-docs. Real scoped-net tests need narrow tool-approved loopback access.
  The source gate includes affected publishing/dist/M6 integration tests;
  run additional package checks only for actual uncovered boundaries. Run
  committed `make check-cited-paths`. No make deps/unrelated lock update if
  outdated checking exposes a new blocker; preserve and report it.
- From Book use candidate-local `lykn test` with repeatable `--docs` for **all
  changed Book paths** and `--fence lisp` (add lykn tag only if present).
  Nonzero actual selection, no hidden skips. Run native positive examples,
  checked/stripped and expected compile-failure controls through the actual
  CLI; public fence compile success alone missed the S01 native catch issue.
- Normal Book `make build-mdbook PUBLISH_CONTENT=target/p12-a01/s02/book`,
  with PATH first `/private/tmp/lykn-p12-a01-tools/bin`; mdbook0.5.4,
  epub0.5.4 and Book-pinned Mermaid0.17.1 already installed task-locally.
  Existing license image fetch needs narrow permitted renderer network.
  Retain Mermaid's build-version warning. `make test-build` and generated
  HTML/EPUB passage/navigation review are required. Record rendered-file
  review versus any actual visual browser inspection; do not invent a screenshot.

Keep significant failures, exits, warnings, selected counts and unrun checks
in `artifacts/cc-evidence.md`, long logs under owned ignored target paths.
Zero tests is not acceptance. No skipping/weakening a gate or generated output
repair. Stop affected work for consequential semantic/scope ambiguity and send
CDC concrete evidence/options; ordinary implementation decisions are yours.

## Commit and return contract

Self-review actual source/Book diff, run gates, then commit source and Book
separately with explicit path lists and **git commit --only**. Both contiguous
trailers are mandatory:

    Co-authored-by: Codex <noreply@openai.com>
    Co-authored-by: Billo AI <ai-engineering@billo.systems>

Write this slice's closing-report.md only on actual return, walking all8 rows
as attested and naming this initial prompt, paired exact commits/branches,
changed paths, actual commands/counts, intake/readback reference and remaining
limits. Include artifact inventory and Bubble-up to the arc: assigned result,
surprises/decisions and complete specified-versus-delivered scope diff. Leave
planning files uncommitted for CDC. Do not claim acceptance or open later work.
Yield both source/Book indexes and mutable outputs explicitly with clean/dirty
state, then stop writes/builds during CDC review. Send concise meaningful
progress and actual blockers promptly; preserve up to five real refinement
passes if CDC issues corrections.
