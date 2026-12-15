# CC assignment — tail-position try contract

Project08 maintenance, Slice06, initial implementation, 2026-12-14. Execute this
assignment and return proposed-done evidence to CDC `/root/cdc_tail_try`.

## Authority, source and ownership

Duncan approved implicit selected-branch values in function tail position plus
the necessary bounded protected checked-exit support. This is a Lykn consistency
choice; JavaScript try itself is statement-only. Normal finally preserves
incoming completion; abrupt finally replaces it. TT-01 is resolved; TT-02 and
TT-03 remain implementation/independent-review gates. Work only this issue's
local candidate; no integration, rebase, cherry-pick, push, remote CI, publication,
release, GitHub mutation, new dependency or unrelated P03 I4 work.

Your requested dispatch is OpenAI `gpt-6-luna`, high reasoning, fresh context;
CDC is separately requested `gpt-6.1-sol`, high. These are selections, not
claims about unreported backend identity. No substitution is authorized.

Exclusive source writer/index owner after this handoff: CC. Source checkout:
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/tail-try-contract/lang`,
branch `codex/tail-try-contract`, clean frozen baseline
`e4d431b7612c785ee624df5e69434d41926de7db`. Verify identity/status first. Other
release/task checkouts can change concurrently; do not integrate them. The task
checkout is outside default writable roots: use properly justified escalated
native execution for authorized writes/builds/commits when needed, never move
the checkout to evade permissions.

Planning home is `/Users/oubiwann/lab/lykn/lang/.worktrees/planning`, branch
`planning`. CDC owns its plans/ledger/prompt/review files. CC may append only
`project08-maintenance/slice06-tail-try-contract/artifacts/cc-execution.md` and
write its `artifacts/cc-proposed-done.md`; do not commit shared planning or touch
other contributors' work. CDC will preserve/commit those records.

All authored helper, script, orchestration, validator, evidence-processing,
JSON and command-construction logic MUST be Lykn. Native shell/CLI is direct
invocation/simple filesystem lifecycle only, not a replacement logic language.
No Python execution is permitted, and no temporary parity exception exists.
Do not substitute Node/handwritten research JavaScript/Ruby/Fennel/jq/shell
logic. Owned compiler product Rust/JavaScript changes are explicitly authorized;
new runtime test/driver/helper logic must be Lykn. Generated output belongs
under ignored task `target/` paths. Repeat this policy in any refinement.

## Reading and intake

Read bounded chunks and recover truncation. Before dependent edits, append a
concise coverage record and source-cited contract readback to cc-execution.md:
required text extent, conditional applicability, baseline/worktree identity,
important invariants, proposed seams and observable checks. Receipts do not
replace comprehension or verification. Missing/conflicting inputs block the
affected work; coherent intake authorizes implementation without another ask.

Required-full, in this order:

1. Task `AGENTS.md`; this prompt; planning Slice06 `slice-plan.md` and `ledger.md`.
2. Task `docs/philosophy.md` and `skills/lykn/SKILL.md`.
3. Installed skill entrypoints `collaboration-framework`, `engineering-methods`,
   `agent-coordination`, `work-verification`, `rust-guidelines`,
   `javascript-deno-guidelines`, `testing`; resolve exact paths through the
   executing session's installed skill catalog. Missing required skills must
   be disclosed and resolved before dependent work.

Required-section (complete named sections plus definitions they depend on):

- engineering-methods `guides/01-engineering-methodology.md`: Notes for Codex,
  shared invariants, Two-Contributor Workflow, Autonomous Mode;
  `guides/07-implementation-prompt-authoring.md`: Required reading and CC intake.
- project-management `guides/README.md`: Autonomous Mode and Expedited Mode;
  planning project08-maintenance/project-plan.md: authority amendment and
  Delivery, verification and closure contract.
- P03 `arc01-compiler-semantic-integrity/slice04-completion-value-flow-integrity/artifacts/incremental-completion-design.md`:
  sections 1, 2 and 4 and the finite I4 exit/async discriminator set in section5.
  These are binding preservation inputs, not authority to implement all I4.
- Rust guides: `11-anti-patterns.md` AP-02, AP-08–AP-10, AP-12;
  `05-type-design.md` TD-03 and TD-06. Use borrowed syntax/explicit private
  state variants, existing diagnostics and no input-driven panics.
- JavaScript/Deno guides: `09-anti-patterns.md` ID-12–ID-13;
  `03-error-handling.md` ID-11 and ID-19. Preserve source shadowing/TDZ and
  actual abrupt precedence. ID-11's SHOULD advice against authoring a return
  in finally is not permission to reject supported source return overrides;
  ID-19 is not permission to insert await into a raw promise-valued return.
- testing `guides/01-testing-discipline.md` and `03-validation-gates.md` full.
- Task guide00 try section, guide05 contracts section, guide06 function/closure,
  scope/hoisting sections and guide07 ID-11. Task guide09 anti-patterns and
  guide16 testing sections relevant to authored Lykn test code before writing it.
- Source seams listed below: read complete relevant functions and their call
  sites before changing them. Inspect Make targets actually invoked and actual
  embedded payload inputs/materialization. No structured-data query population
  is required for this assignment.

Conditional: load additional source/domain sections when a touched construct
requires them; record trigger and complete extent. Historical DD-50.6 is
reference-only except its statement-only diagnostic obligation already carried
below. Do not treat superseded investigation-only or first-failure-stop prompts
from P03 as this assignment's authority.

## Binding semantic contract

- The exact issue source
  `(func try-tail :args (:number x) :body (try (+ x 3) (catch e 0)))`
  called with39 produces42. Selected catch final values participate similarly.
- Admit try only on semantic function result-tail routes, including tail
  branches/groupings and macro-produced tail try. Ordinary statement try and
  arbitrary Assign/bind/argument try positions are not newly value-producing.
  `finally` has statement use: its ordinary final expression contributes no
  implicit function value. Explicit transfers inside it retain their meaning.
- Return targets the nearest semantic function; throw identity is preserved;
  break/continue retain source loop/switch/label targets. Synthetic transport
  functions/labels cannot become targets, and user catch never receives a
  compiler return token. Nested genuine functions/classes remain boundaries.
- Evaluate each return operand once at its original point inside its original
  catch scope. Settle all user finalizers before checking the actual outgoing
  type/post once; no check on uncaught throws or cancelled returns. Type check
  precedes post when both are present, with existing callee blame. Body-local
  post capture, shadowing, function hoisting and TDZ survive.
- Keep Normal(NoValue) distinct from Value(undefined). Empty/statement-only
  branch normal fallthrough has no implicit value; unannotated/any functions
  can finish undefined. Checked non-void/post result routes retain a clear
  statement-only diagnostic when their settled normal completion can be
  valueless. Account for an always-abrupt finalizer replacing that path; do
  not diagnose an all-abrupt path as an ordinary missing value. Explicit
  undefined is a value subject to normal type/post checking.
- Preserve :void statement bodies and stripped checks. Async source await
  resolves at its original point, finalizers settle, checks inspect the source
  outgoing operand, then the semantic async function adopts it. No new async
  transport wrapper/await or untaken suspension. Preserve generator/yield
  policy; do not silently generalize genfunc/genfn into this new feature.

## Recommended implementation spine

CDC inspected e4d431b7. You independently evaluate this recipe and may improve
private mechanics while preserving the contract; explain improvements on
return. Consequential scope/policy changes require CDC resolution first.

1. Native: `semantic_roles.rs::function_body_use` currently gives try statement
   use; `emitter/forms.rs::emit_direct_tail` has no try adapter;
   `emit_direct_try_children` emits every body as statements. Add a private
   function-result-tail adapter that uses existing direct destinations for
   try/catch branch tails, leaving finalizer statements and non-Return
   consumption unchanged. Preserve NoValue/reachability summaries for checked
   diagnostics. Reuse existing direct if/do/match/let routes rather than a
   control-bearing IIFE.
2. Native `emit_func_single` currently selects direct returns only without
   post/checked return type; checked routes capture a final expression. Add the
   new protected exit path only to affected tail-try clauses, including their
   prefix exits. Cover multi-clause func and fn/lambda result bodies; each
   clause owns its type/post. Other funcs keep their existing emission path.
3. Checked exit observer: keep source top-level declarations in original scope.
   After direct body lowering, put a compiler-owned native try/finally observer
   around each executable top-level statement region with a current-function
   return, including terminal try. Do not wrap the entire function body, move
   declarations or move post into an accessor/async closure. Existing native
   emit_bind and public expandDirectBind already split admitted transfer-bearing
   simple initializers into `let private; completion-block; const source=private`;
   observe the executable block, keep both declarations in place.
4. Transform current-function return operands into capture + native return,
   preserving anonymous value names with existing private-value safeguards.
   Use private hygienic result storage and pending state. At EVERY source
   finalizer save BOTH pending marker and result in region-local storage,
   clear active state, run cleanup, mark normal only on fallthrough, and in a
   generated finally restore the saved pair only if cleanup completed normally.
   A cleanup return installs its replacement pair; throw/break/continue leaves
   cleared state. Native JS implements the actual abrupt control. An observer
   finally checks pending settled value only; its post stays in the original
   lexical parent/semantic async function. This is a region stack, not one
   global pending flag or an unconditional break-to-epilogue.
5. Public compiler: `surface-helpers.js::wrapReturnLast` preserves try as
   statement-only; classifier.js buildSingleClauseFunc/buildMultiClauseFunc
   build checked capture before inner macros expand. `expander-core.js` owns
   actual fixed-point expansion, lexical environments and direct completion.
   Add a PRIVATE function-local deferred exit specification consumed in this
   existing expander, selecting the new path after a once-expanded body plan.
   Preserve sequential macro expansion and lexical/binding context with
   bindingScopePlan/expandChildrenSeq/extendAfterExpanded/functionRegionLayout;
   do not expand macros twice just to detect try. Delay the checked wrapper
   choice, not source macro execution. Retain the once-expanded private body
   plan for either new tail-try emission or existing checked emission; ordinary
   checked functions must keep behavior. No general public AST/phase migration.
   Current cloneOccurrenceSyntax preserves marked kernel roots by identity;
   deferred specs on such compiler-owned roots can survive that private seam.
   Prove actual survival through user-macro clone paths, and consume all specs
   before public expand/expanded-kernel JSON/compile boundaries. A private
   provenance/deferred-body adapter is within this assignment; if a specific
   supported construct cannot preserve semantics without broader architecture,
   report the exact counterexample before broadening work.
6. Use role-aware traversal and existing function/class layouts. Do not scan
   quoted data, parameter names, property keys or pattern syntax for transfers;
   do not rewrite nested semantic functions' returns. Genuine macro-generated
   functions remain boundaries; a macro-generated try does not become one.
7. Refresh actual compiler delivery inputs by repository tooling, including
   native embedded macro evaluator and public/browser paths where affected.
   Add executable Lykn source regressions and update guides00/06, source skill
   and relevant contract/error guidance. Add a dated DD-50.6 amendment in this
   slice's execution/proposed-done record for CDC to route into planning; never
   silently rewrite its historical prompt or P03 acceptance.

Use small private Rust types/enums (TD-06 SHOULD), borrowed syntax inputs and
existing diagnostics. JavaScript compiler modules use existing ESM/import maps,
private state and source identifier allocation. Repository Deno/Make policy
overrides the generic skill's Biome/npm configuration examples. No public API
removal, new runtime dependency, new deployment contract or normalizer bypass.

## Discriminating checks and gates

Before changes, compile/run the exact issue witness and explicit-return control
on task-built native and public compiler routes, preserving source/generated
output/exits. No need to run an entire pre-change full suite. Reuse existing
compile helpers for convergence where applicable, but runtime proof executes
BOTH generated artifacts; text equality is not runtime proof.

Build source fixtures and Lykn test/driver logic under appropriate existing
test homes; ignored generated artifacts under target/tail-try-contract/. Deno
2.9.6 was observed. Native direct compile command is `bin/lykn compile
--source-context-path <task-root> <fixture>` after repository build. Public
surface `packages/lang/mod.js::lykn` is the runtime compile route; also prove
public expand→JSON clone→compile retains final output without private metadata.
Use existing tests/helpers when adequate; do not build a reusable validator.

Required observable matrix on native/public, focused tests with exact expected
values/effect sequences and failure identities:

| Case | Oracle / plausible wrong approach rejected |
| --- | --- |
| exact try-tail(39), selected catch, explicit returns | 42; selected catch value; unchanged explicit result |
| try and catch effects; normal finally expression99 | selected branch result survives, cleanup once; finally99 not implicit result |
| finally return2 over return1 and over throw sentinel | only2 checked/returned; source throw replaced |
| return operand throws sentinel | original catch sees same object once; selected catch result returned |
| uncaught throw/finally throw | exact sentinel identity and no post/type normal-exit effect |
| outer return1; cleanup return2 then its inner finally throws caught normally inside cleanup | restore/check/return1, never stale2 |
| inner return cancelled by cleanup throw caught by enclosing catch | cancelled return not resurrected; next selected value wins |
| finally break/continue cancelling return | original label/loop reached, correct next value, cancelled result not checked |
| typed/post pass and fail, simultaneous type/post | finalizers precede checks; once only; type before post; callee blame |
| post body-local capture, shadowed local, early prefix return before bind | original local observed; correct binding; TDZ ReferenceError preserved |
| function declaration used before declaration in affected clause | original hoisting/capture preserved |
| early return in prefix statement and admitted bind initializer | same settled checking as terminal try; no unchecked prefix escape |
| empty/no-value branch vs explicit undefined; all-abrupt/finalizer override | retained diagnostic vs real runtime value; no fabricated success |
| fn/lambda, multi-clause and nested genuine function/class | correct result and target; no outer return interception of nested result |
| tail macro produces try; macro introduces genuine function | both compilers agree; target boundaries differ appropriately |
| macro expansion counter/order | each macro occurrence expands once in existing order; no detector double expansion |
| async explicit await/raw Promise and post-await | source operand checking/adoption and pre-await synchrony preserved; no transport await |
| :void, :any, stripped assertions; ordinary statement try/non-tail Assign | retained policy, no new expression try or unexpected checks |
| existing generators and ordinary checked funcs | no regression or new yield/function boundary |

Inspect every generated snapshot manually. Focused tests first, then mandatory
task `make check` and committed `make check-cited-paths`; do not repeat docs
tests already included by make check. Use full `make test-suite` if make check's
actual target graph does not cover new public/Lykn tests. If delivery changes
package contents, execute affected actual package/browser/embedded consumer
proof, not merely source presence. Preserve command failures, warnings,
selection denominators and unruns. No silent check weakening, added normalizer
rule, permission grant or safety-bypass flag.

## Commit and return

You may make local task commits, before independent acceptance. First report
the exact changed-path list to CDC; use explicit paths with `git commit --only`,
never blanket-stage. Both contiguous trailers are mandatory:

```text
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>
```

Return exact source commits/status, actual source paths/implementation approach,
all test commands/exits/counts and generated/runtime observations, linked raw
failures, intake coverage/readback and per-TT evidence. Explain limitations and
any recipe improvements. Remain proposed-done until CDC independent source and
runtime/full-gate reproduction. No source mutation by CDC during your ownership.
Initial assignment is not a refinement; maximum five later corrective attempts,
preserved numbered prompts and failure counts. Pause material scope ambiguity,
new Operator gates or exhausted correction budget; do not invent acceptance.
