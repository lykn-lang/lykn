# S02e correction 1 — exact-use checks without broader enrollment

Sol 6.1 High CDC directs Luna 6 High CC. This is **substantive correction 1**
after the initial candidate's material admission regressions. Preserve initial
and iteration01 prompts and all candidate/red/failed/retried outputs. The initial
scope, four ledger rows, write ownership, task-only Cargo/staging window and
freeze handoff remain binding. **No Python execution is permitted. All newly
authored helper/orchestration/validator/evidence/command logic remains Surface
Lykn; no Ruby, Fennel, handwritten JavaScript/Node or shell scripting substitute.**
Existing product Rust/JS and product test homes retain their assigned languages.

## Reproduced finding and bounded contract

Lead preview patch digest prefix `92eecf5e`, task CLI digest prefix `20d9090782`,
passes the original 320 intended observations and retained grouped limitations
but changes unrelated admission and established host diagnostics. Exact primary
evidence is task `target/p21-lead/s02e/admission-before/inputs`,
`admission-before.log`, and `preview/admission.log`. Required-full: this prompt;
required-data: read all twelve input bodies and all before/preview rows, recording
actual extents and exceptions in `artifacts/cc-execution.md`. Read the directly
affected source helpers completely before repair, and the installed
prompt-authoring guide's Corrective iterations section.

The blanket native `check_expr` path enrolls generic/raw expressions that were
previously outside these checks. The generic fallback in the existing stored-use
visitor can also enroll unrelated generic calls when reused for skipped paths.
JS's unconditional skipped `checkValueTree` does more than exact call admission:
it validates generic values/owners and can mutate module-wide state through
`clearValueFacts()` even when its local `env` was copied. Merely passing a copied
Map is therefore not sufficient isolation. Selected-first inference also changed
native host `both-false` from the earlier source arm's type diagnostic at 2:29
to the selected later arm's arity diagnostic at 2:36.

Binding: validate new exact stored uses only; do not add general generic/owner/
value checks. Preserve original host/source diagnostic ordering and do not
duplicate a visited path or its diagnostic/effect. Quotes are data for this
analysis. Do not implement a quote runtime/emitter fix.

## Recommended repair

1. Replace broad newly covered module `check_expr` enrollment with an explicit
   exact-use-only path using the incoming environment. Keep existing module
   inference/check policies and their invalidations separately intact. Do not
   replace the old whole-module policy or seed any walk from end facts.
2. Give the reused native visitor an explicit use-only context (or an equivalent
   narrowly scoped helper) that recognizes actual resolved exact function facts,
   with no generic-function/catalog fallback. Preserve role-aware local aliases,
   typed slots, scalar facts needed by their arguments and local shadows. It
   must still descend through an unrelated call's operands to find exact uses,
   without treating that enclosing generic/host call as a new admission target.
   Skip quote/quasiquote/syntax-quote before inspecting their contents.
3. Separate the new skipped-use pass from existing host inference order. The
   baseline host `both-true` and `both-false` diagnostics both name the earlier
   source arm's wrong string, not the later wrong arity. Preserve that first
   diagnostic and ordering. Check each new exact use once, with isolated skipped
   state; retain selected outgoing state and ordinary return behavior.
4. In JS, use an explicit exact-use-only context/path that obtains exact-call
   identity from the current local facts/fixed instance lookup with existing
   shadow rules. No textual/string search as a substitute for semantic identity.
   Do not run generic owner/value escape checks in this path. Local binding
   simulation may track only the evidence needed for exact uses without
   registering declarations or clearing module global catalogs. Skipped
   validation must not call global `clearValueFacts`, registerFixedFunction,
   mutate global binding/finiteness tracking or retain skipped effects. Preserve
   the existing main inference/check path for selected result/effects.
5. Preserve successful MCAL repair, alias/let/do/nested/generic-neighbour
   controls and established ordinary/local/host behavior. Add durable native and
   Public/browser tests for no-slot generic admission, quote non-traversal,
   established host diagnostic order and skipped-state isolation; keep existing
   positive effects/shadow tests. Generic/owner preservation witnesses should
   have and lack an unrelated exact slot to prevent a broad "any slot exists"
   gate from masquerading as actual exact-use identity.

These are behavioral requirements and a recommended implementation shape.
Private factoring is local discretion; explain any contract-preserving
alternative. Do not solve this by suppressing relevant diagnostics, swallowing
all exceptions or weakening the source fixture/oracle.

## Exact preservation oracles

| Witness | Required current-slice disposition |
| --- | --- |
| `quote` | All four compile; native check accepts. Emitted program's existing `ReferenceError: quote is not defined` remains explicitly outside this repair. Count compilation preservation, not successful runtime. |
| `quote-skipped` | All four compile/run and print 42. |
| `generic-bare` | Native check and both native routes preserve acceptance/output 42; Public/browser retain their existing generic arity rejection. Do not broaden native enrollment to align it here. |
| `generic-use`, `generic-bind`, `generic-bind-slot`, `owner`, `generic-ok` | All routes retain successful compilation/execution/output 42. The unrelated exact slot does not authorize generic/owner/value enrollment. |
| `no-slots` | All routes retain output 1. |
| `both-true` | Native first diagnostic remains 2:28 wrong-string input. Public/browser remain wrong-input errors for step. |
| `both-false` | Native first diagnostic remains 2:29 wrong-string input, not 2:36 arity. Public/browser remain wrong-input errors for step. |
| `in-order` | Native first diagnostic remains 2:28 wrong-string input. JS keeps its wrong-input error. |

Run the relevant existing 320-route/80-native-check populations again after
repair, preserving 134 successful executions, 184 intended rejections and two
explicit grouped-scalar JS limitations. Do not count those two as successful
MCAL rejections. Re-run affected native/JS focused tests, fresh mirror/CLI/staged
identity and original lesson output/final value. Lead's unchanged historical
1,560 results do not excuse these newly reproduced composition failures.

Return actual commands/exits/outputs/diagnostics and counts, which earlier
claims were invalidated, retained independent evidence if applicable, exact dirty
paths and fresh tool identity. MC-01–04 remain open until independent disposition;
MC-04 additionally awaits lead full/size/replay/committed citation and pin. Stop
task builds/staging at product freeze and return that window. Do not edit after
freeze without reopening through CDC. Five substantive corrections is the limit;
escalate before a sixth rather than silently extending the loop.
