# CC assignment — Project12 Arc01 S01 abrupt tail completion

Execute this initial implementation assignment and return the paired candidate
to CDC for independent review. Current assignment is this file, as recorded in
`slice-plan.md`. Issued 2026-12-16; no predecessor; refinement passes 0/5.

## Authority, homes and ownership

Duncan explicitly selected Autonomous Mode for **the whole Arc01 only**, CDC
OpenAI `gpt-6.1-sol` high reasoning and CC OpenAI `gpt-6-luna` high reasoning.
You are CC on that selected configuration; acknowledge it and do not substitute.
The governing project/arc authority records his exact instruction. Two-contributor
workflow; CDC designs and independently reviews your source and Book work.
You may implement, test and locally commit within this slice; you cannot accept
your own work. No merge, rebase, cherry-pick, push, hosted CI, external message,
publication or release. Do not open S02 or Arc02. Raise concrete problems to CDC;
routine handoff does not need another Operator approval.

- Source: `/private/tmp/lykn-p12-a01-source`, branch `codex/p12-a01-source`,
  baseline `c12e0da7373079be16b7f06a6cf45687a486242c`.
- Book: `/private/tmp/lykn-p12-a01-book`, branch `codex/p12-a01-book`, baseline
  `28d1e050a36a82c6ee5f4fc3f08737a522fae30d`.
- Planning: `/Users/oubiwann/lab/lykn/lang/.worktrees/planning`, branch
  `planning`; project `project12-language-workflow-hardening`; this slice is
  `arc01-compiler-control-and-references/slice01-abrupt-tail-completion/`.
  Initial plan base `a848661a`; the issuing commit adds the current open set.

You receive exclusive mutation/index ownership of both dedicated task worktrees
until return; serialize builds/installs/tests using them. CDC owns planning;
you may write only this slice's `artifacts/cc-evidence.md` and eventual
`closing-report.md` there; leave ledger status/acceptance and other planning
files to CDC. Preserve unrelated concurrent Project09 planning work. Revalidate
worktree lists, branches, HEADs and status before editing and at handoff. Do not
touch release homes, Book main or other task trees. Explicitly yield mutation
ownership on return with exact commits and clean/dirty state.

**Binding tooling rule:** authored helper, script, validator, evidence-processing,
JSON, orchestration and command-construction logic MUST be Lykn. No Python
execution is permitted; no temporary parity exception is authorized. No npm or
Node executable, no Elixir. Native shell/CLI is for direct invocation/simple
filesystem lifecycle, not replacement logic. Compiler contributor Cargo/Deno/
Make operations and actual maintained compiler JavaScript edits are permitted.
Generated JS/maps are compiler-owned and must never be hand-edited; generated
outputs belong under ignored `target/`. Embedded tracked source mirrors are
delivery inputs and must faithfully mirror their maintained source counterparts.
Never auto-accept snapshots or introduce allow-dirty/force/no-verify/unsafe/
skip-checks or implicit broader Deno permissions. Preserve actual failures.

## Required reading and intake

Load the following into your own context **before dependent edits**. Use bounded
reads and recover every omitted/truncated required extent. Record actual loaded
ranges, source states, data queries, exclusions and missing items in
`artifacts/cc-evidence.md`; hashes or headings alone are not reading. Then give
a concise source-cited contract readback covering ownership/exclusions, normal
versus abrupt completion, result/check ordering, route parity, paired Book and
real acceptance gates. A checklist alone does not demonstrate understanding.
Resolve conflicts/missing required content with CDC before dependent work; once
the contract is coherent, execute without a new permission request.

Paths below use source/Book/planning homes above. Installed skills root is
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills`;
resolve catalog skills there, without installing or recreating paths.

| Order | Category | Exact material and scope | Purpose |
| --- | --- | --- | --- |
| 1 | Required-full | This prompt, sibling `slice-plan.md` and `ledger.md`; source and Book `AGENTS.md` | Current contract and eight rows |
| 2 | Required-section | Project plan “Active Arc01 execution authority”, “Lykn Book delivery for every change”, “Verification, integration and exit criteria”; arc plan full | Authority, route/Book boundaries and composition |
| 3 | Required-full | `collaboration-framework/SKILL.md`, `work-verification/SKILL.md`, `testing/SKILL.md`, `rust-guidelines/SKILL.md`, `javascript-deno-guidelines/SKILL.md`; source `skills/lykn/SKILL.md` | Working floor and actual domains |
| 4 | Required-section | `engineering-methods/guides/01-engineering-methodology.md`: “Roles and Shared Invariants” and complete “Autonomous Mode”; `engineering-methods/guides/07-implementation-prompt-authoring.md`: “Required reading and CC intake”; `work-verification/guides/01-ledger-discipline.md` and `02-evidence-strength.md` full; `testing/guides/01-testing-discipline.md`, `03-validation-gates.md` full | Independent evaluation, genuine gates, intake and evidence |
| 5 | Required-section | Rust `guides/11-anti-patterns.md` AP-02, AP-05, AP-06, AP-09, AP-12, AP-18 and summary; JS `guides/09-anti-patterns.md` ID-01–03; `guides/03-error-handling.md` ID-01–04; `guides/12-deno/12-02-testing.md` ID-01–04 | Borrowed AST/private invariants, identity and real awaited runtime tests |
| 6 | Required-section | Source `docs/philosophy.md`: preamble, three principles, contributor implications; `docs/guides/09-anti-patterns.md` ID-01–04 and any rules actually needed by new Lykn code; `docs/guides/16-testing.md`: DSL and documentation tests | Source-only authoring and real fence controls |
| 7 | Required-section | Native `crates/lykn-lang/src/emitter/forms.rs`: `emit_direct_tail`, `emit_direct_function_body`, `emit_function_body`, `has_tail_try`, `TailNormal` through `tail_normal`, `capture_checked_exits`, `emit_tail_try_function_body`, `emit_func_single_mode`, `emit_func_multi`, `emit_match_statement_inner`; public `packages/lang/classifier.js`: `mayHaveTailTry`, `deferredExitSpec`, `buildSingleClauseFunc`, `buildMultiClauseFunc`; `packages/lang/expander-core.js`: direct result emission, `exitShape`, `captureExit`, `expandDeferredExitBody` and callers | Actual adaptation boundaries; inspect complete symbols and needed dependencies |
| 8 | Required-section | `test/forms/tail-try_test.lykn` and `test/fixtures/tail-try-contract/runtime.lykn` full; `test/forms/throw.test.js` full; `crates/lykn-lang/src/expander/embedded.rs`: materialization/cache and relevant tests; Makefile `fresh-artifacts`, test, lint, check/check-deps/citation and publishing targets; source project.json full | Reuse harness, fresh candidate and delivery boundaries |
| 9 | Required-full | Book `src/part2/chapter7/1-func.md`, `src/part2/chapter8/1-contracts.md`, `src/part2/chapter8/5-strip-assertions.md`, `src/part2/chapter9/5-exceptions.md`, `src/part7/chapter33/4-three-phases.md`, Book Makefile and book.toml | All five paired lessons, normal HTML/EPUB |
| 10 | Required-data | Planning `backlog/full-stack-2026-12-16/repros/compiler/minimal-tail-throw.lykn` full and `backlog/discoveries.md` complete D-2609-JSCF section including 2026-12-15 retained inspect example | Exact two specimen population; retain commands, routes and counts |
| 11 | Conditional | Any newly encountered binding source dependency before changing its dependent code; review `project-management/guides/04-closing-slices.md` before writing close, and iteration preservation rules if an iteration is issued | Do not infer historical whole-project scope |

Original assessment/intake history is reference-only except the exact specimens
above. Do not start another audit or research tranche. This is routine source
inspection/implementation within the agreed bounded repair; consequential unknowns
return to CDC instead of an open-ended inquiry.

## Binding behavior and preserved contracts

1. `(func rethrow :args (:any error) :returns :object :body (throw error))`
   must emit valid executable code. Its caller catches **the same object**;
   the throw operand and preceding effects occur once in source order. No
   return-type/postcondition check runs on that abrupt exit. Typed return
   annotation describes normal returns, not thrown objects.
2. The retained `inspect` match example from D-2609-JSCF must run unchanged:
   object code7 returns7; nonmatching input throws its intended Error. A
   throwing fallback must not invalidate a successful arm at JS parse time.
3. Cover default/stripped native builds, typed and `:any`/unannotated functions,
   postcondition-bearing variants and applicable existing multi-clause paths.
   Preserve normal-return type checking and postcondition order/count, existing
   finalizer settling, thrown Error identity, lexical scope/TDZ, macro expansion
   once and generated-name hygiene. Keep static reachable NoValue diagnostics
   and true consumed no-else rejection. Do not weaken return annotations or
   introduce `(do (throw ...))` workarounds into the subject fixtures.
4. Maintained native/public/browser/public-expanded-JSON/embedded compiler routes
   must execute affected behavior. A source-grounded exclusion needs CDC review;
   no silent backend omission. This does not promise unsupported expression try
   or fix wider Project07 constructor/control shapes.
5. Every delivery change carries the five Book page updates and actual tests/
   normal format/render evidence in this same slice. No source-only acceptance.

## Implementation recipe

**Recommended organizing idea:** route abrupt result tails through existing
direct completion machinery before any result initializer is constructed. Reuse
the checked exit adapter so checks observe only surviving normal returns, after
finalizers. A syntactic throw remains a statement; it is not a JavaScript value.
Keep helpers private, borrowed AST inputs and the current closed completion
enums. No new dependency, public API or concurrency/resource subsystem is needed.
Applied Rust AP-02/06 and JS Error ID-01/04 support these choices; direct Error
propagation is required here even though error chaining is appropriate when
application code deliberately adds context. Do not wrap the user's Error.

1. Reproduce both specimens with a freshly built task compiler and inspect
   relevant public behavior. Record the baseline failure distinctly from the
   repaired run. Use existing test fixture/harness homes; add one focused Lykn
   runtime fixture if needed rather than another validation product.
2. Native `emitter/forms.rs`: extend result-tail selection beyond the existing
   `has_tail_try` special case to recognize the bounded direct throw and throw
   in match result arms (and tail containers needed to carry those forms).
   A private syntax predicate or precisely generalized existing predicate is
   local discretion; it must follow only result tails and never nested function
   bodies/call argument populations. Use `emit_direct_function_body` and the
   existing checked-exit observer where needed. Preserve normal value handling,
   static NoValue distinction and finalizer semantics. The unchecked/stripped
   route must also avoid `return throw`. Apply the same bounded contract to
   relevant multi-clause and anonymous paths, without broadening their semantics.
   Review `emit_match_statement_inner` and conversion boundaries: fallback
   statements must remain abrupt when a match is adapted to a function result.
3. Public `classifier.js`: defer abrupt-tail functions using the existing
   deferred function-body specification, preserving macro detection. Match the
   native result-tail population. In `expander-core.js` do not let the ordinary
   checked `!affected` fallback capture an abrupt transfer as an initializer.
   Extend its affected/completion decision using existing direct-result blocks/
   exit-shape machinery so selected normal returns get checks and selected
   throw paths skip them. Do not make source macro execution part of detection,
   re-expand macros, serialize private metadata into public JSON or search
   nested callable bodies. Check browser expansion which shares this core.
4. Add real behavioral regressions extending the existing tail-try harness and
   fixtures (or a tightly adjacent clearly named fixture). Use independent
   expected values/identity/traces, not only generated-string snapshots or
   cross-compiler equality. Representative oracle: source appends `before`,
   obtains original Error once, appends `operand`, throws, caller appends
   `caught`; exact trace excludes `post`. Normal match success gives7 and one
   postcheck; typed mismatch produces TypeError. Include a valid normal result
   to reject a patch which simply drops checks and a throwing operand to reject
   duplicate evaluation. Retain tail-try and anonymous-body suites, genuine
   consumed-if negative and NoValue negative. No irrelevant hard coverage goal.
5. Refresh each changed maintained public file into its exact tracked
   `crates/lykn-lang/embedded/packages/lang/` mirror by direct copying. These
   are source payloads, not compiled-output repair. Rebuild task-local release
   binary and `bin/lykn`/built packages. Embedded cache readiness checks config/
   lock, not every source byte, so use a fresh task-owned `XDG_CACHE_HOME`
   for embedded evidence rather than trusting a prior version-labelled cache.
   Exercise the materialized embedded compiler with actual candidate bytes and
   existing embedded/package tests. Never alter shared installed/cache bytes.
6. Book all five mapped pages: add complete small throw/caller examples,
   normal-return-only type/post explanation, explicit preservation under
   `--strip-assertions`, and accurate emission-phase description. Correct the
   exception page's “no surface transformation” claim where it conflicts with
   result-tail adaptation. Preserve existing useful teaching, `lisp` tags,
   supported `lykn` commands and navigation. Match chapter reading level;
   source backend names belong only in compiler chapter context. Do not add
   unrelated rewrites, edition claims or Chapter39. Update relevant source
   guide wording only where the corrected contract needs it.
7. Self-review all changed source/prose and generated artifacts; run gates below;
   locally commit explicit source and Book path lists with required trailers.
   `git commit --only` is mandatory. If substantive unexpected behavior cannot
   be resolved within this contract, stop affected changes and report to CDC.

## Verification requirements

Use candidate-resident `bin/lykn` freshly built from this checkout, never the
installed baseline binary as candidate evidence. Deno2.9.6 is available at
`/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime/deno`; prepend that
directory and candidate bin to PATH without exposing npm/Node executables.
Cargo and Book tools are in `/Users/oubiwann/.cargo/bin`; current standard Deno
cache `/Users/oubiwann/Library/Caches/deno` contains entries but is not proof
all dependencies load. Do not claim a dependency-loading failure as a failed
behavioral test or zero tests as success. Use task-owned outputs/caches where
necessary and record their configuration. No implicit permission grants.

- Focused native emitter/compiler tests, real Lykn tail-try/throw regression
  suites, actual public/browser/JSON/embedded routes. `make fresh-artifacts`
  establishes `bin/lykn` and built package inputs. Run focused `bin/lykn test
  <actual paths>`; raw Deno contributor testing, if used, is `deno test --config
  project.json -A test/<actual selection>`, scoped to test/. Do not handcraft
  JavaScript helpers for evidence; new harness logic must be Lykn.
- Full source `make check` is mandatory and already includes docs. Inspect
  Makefile prerequisites, including dependency tooling/network availability,
  and record any true infrastructure block. No skipping a prerequisite or
  substituting a narrower command as full-gate acceptance. Run affected
  delivery/package tests and source `make check-cited-paths` after the source
  commit so it evaluates actual committed HEAD. No hosted CI/publication.
- From Book checkout, run actual candidate `/private/tmp/lykn-p12-a01-source/bin/lykn
  test --docs <each of five changed paths> --fence lisp`; add `--fence lykn` only
  if such tags actually exist. Record nonzero selection and actual denominator.
  Execute explicit expected throw/rejection controls and checked/stripped CLI
  examples that normal fence extraction cannot prove. Do not label unrelated
  old stale fences fixed or skip them silently; report exact failures to CDC.
- Run Book's normal `make build-mdbook` (HTML and EPUB per book.toml), applicable
  build-tool checks and navigation/link review. Initial PATH has mdbook and
  mdbook-mermaid but no mdbook-epub; locate an existing supported binary or
  report the exact prerequisite. A missing tool does not waive EPUB. Keep
  generated formats in the task-owned ignored output home as normal Book
  configuration permits. Review generated passages/navigation in context and
  record what was actually inspected; source prose presence is not rendered
  evidence. CDC will independently inspect/reproduce the paired result.

Preserve exits, failures, warnings, actual selections and check limits in
`artifacts/cc-evidence.md` without huge duplicated payloads. Distinguish normal
success, expected rejection, dependency loading failure, timeout and unrun.
Never auto-accept snapshots or “fix” generated outputs to pass a test.

## Return and commits

Commit source and Book separately, using explicit files actually changed and
`git commit --only`; both contiguous trailers are required:

    Co-authored-by: Codex <noreply@openai.com>
    Co-authored-by: Billo AI <ai-engineering@billo.systems>

Before returning, write `closing-report.md` naming this exact initial prompt,
paired commits/branches, changed paths, all eight ledger IDs with attested
evidence and unresolved checks. Include the actual intake log reference,
artifact inventory and “Bubble-up to the arc”: assigned capability delivered or
held, surprises/decisions, and complete specified-versus-delivered scope diff.
Do not mark independent acceptance or close/open slices. Leave planning changes
uncommitted for CDC unless CDC specifically hands off their index ownership.

Report candidate status, commands/counts/limits, source/Book commits, any
contract-preserving implementation alternative with grounds, and all actual
blockers promptly. Yield source/Book mutation/index ownership explicitly; make
no further edits/builds there during CDC review. The first implementation is
not automatically the last: CDC may issue up to five real refinement passes.
