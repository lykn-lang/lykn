# LS-05 — bounded return evidence and stored uses

Same Luna 6 High CC / Sol 6.1 High CDC, Autonomous Mode. Source only callbacks
codex/p21-a01-callbacks at clean 0c440763. Release CI 51542455111 passed all six
jobs on that SHA; lead authorizes this assignment and agreed CDC scope readback.

Required-full: this prompt, slice-plan.md, ledger.md, source AGENTS,
../artifacts/ls04-amended.md. Required-section, complete bodies: native
check_stored_function_uses, infer_let/restore_let_scope, infer_expr slot-call
branch, infer_if, check_expected_return and ordered explicit-return pass;
JS checkValueTree, inferExpression do/let/slot paths, local binding installation,
primitiveConsumers and parseAppliedFunction. Record loaded ranges/readback in
artifacts/cc-ls05.md before edits. Apply framework 3.2, Rust, JS/Deno, testing
and repository Lykn guidance. Prior prompts/size history are reference-only.

Required-data: all lead five/inputs and edges cases under
target/p21-lead/ls-release/target/p21-lead, with baseline five.log/observations
and lead scorer. Read each relevant source witness and retain all four-route
statuses, values/diagnostics and exclusions. Original six outstanding records
are four known-result routes plus two native skipped-host-argument routes.

Binding contract: compare ordinary return annotations ONLY against proved
stored-slot result evidence, including supported callable aliases. Unknown,
opaque, non-slot and :any returns keep their existing behavior. Do not create
a general ordinary return checker or infer factory return signatures. Literal
branch result inference stays unchanged; independent static use checking still
rejects bad slot arguments/arity in skipped branches. Definitions/unresolved
names never gain call authority by spelling. No new syntax/module authority.

Recommended source route:

1. Reuse the native ordinary stored-use visitor and JS checkValueTree lexical
   environments. Carry the owning ordinary return context only into actual
   normal tails/explicit exits, resetting it across nested callable boundaries.
   Obtain the result from already proved exact slot facts and existing direct
   call checks. Preserve non-slot literal/opaque behavior; do not demand missing
   evidence from ordinary returns. Keep unselected normal-result facts out of
   result inference while visiting all branches for invalid uses. An abrupt
   prefix supplies no later normal tail proof. Avoid duplicate checks/effects.
2. Native infer_let currently deliberately returns no value. Propagate only
   already justified stable scalar normal-tail evidence using existing inference,
   initializer order and canonical scope/effect restoration. No referent or
   callable fact may escape just because a scope ended. Keep unknown/erased
   evidence unknown. Do not expand arithmetic: (+ (+ m k) n) remains unproved.
   Preserve the JS local paths' same finite/Any/shadow policies.
3. Reuse that scope-aware structural stored-use mechanism at module host-call
   operands under saved/restored flow, then let normal checking apply actual
   effects once. Do not globally alter infer_if to inspect its unselected value
   branch for result facts. No second binder/checker or detached authority map.
4. Where ordinary local aliases of a proven module slot currently hit JS escape
   rejection, reuse the existing fixed-instance/local-alias lookup. Respect local
   masks and explicit Any/function erasure. Never infer an exact signature from
   an ordinary unannotated lambda, host callable or broad factory.

Test first on the real two failures. Cover direct/local/alias/do/let known
contradictions, matching returns, statement prefixes, abrupt paths, nested
callables, restored shadowing, unknown/host/non-slot/:any controls, skipped
then/else/nested/arity uses, let scalar/sequence/shadow positives and erased or
unproved negatives, with/without generic activation. Pair positive values with
intended compile diagnostics across native checked/stripped and Public/browser.
NE-C05 typed terminal explicit return already emits invalid JS on all routes:
keep its positive as a legacy emitter control, not runtime success. Wrong
explicit known returns must receive the intended static diagnosis. No emitter
work. Plain alias baseline escape is a distinct static category, not evidence
that return contradiction is checked. Preserve LS-01 through LS-04 and C1/C2.

Product paths initially: analysis/parametric_construction.rs, expander-core.js
and its identical embedded mirror, directly related existing Rust/JS tests.
Other modules or broader prerequisites require lead review before edits. No
factories/S03, LS-06 teaching, Book, resolver/binding role or API expansion.

Measure first meaningful JS change with unchanged pinned Deno 2.7.7 DD-37,
effective callbacks Git root verified. Baseline 840,229 / 387,757 / 114,735;
temporary cap 122,880. No baseline/comparator/tool/threshold change. Refresh
embedded via make refresh-embedded-compiler and compare all paths before Cargo.
Coordinate package staging and Cargo with CDC/lead; no competing release build,
make clean or silent bin replacement. Macro-sensitive replays need fresh absolute
XDG, normal DENO_DIR and extracted-source comparison. Preserve every failure.

Scratch target/p21-cc/s02b-ls05. Report early size and causal gaps promptly;
freeze exact hashes/focused results for CDC independent review and lead fresh
CLI/full gates. Five bounded correction cycles, then escalate. No Git mutation,
release integration, role/model change, delegation or external action.

All helper/script/orchestration/validator/evidence/JSON/command logic must be
Lykn. No Python execution, Ruby, Fennel, handwritten JS/Node tooling or shell
logic. Rust/JS product tests and native CLI/simple lifecycle are allowed.
No dependency, syntax, policy/cap or other worktree/source-scope changes.
