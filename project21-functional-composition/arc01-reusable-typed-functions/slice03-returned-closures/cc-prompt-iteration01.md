# S03 initial implementation evidence supplement

OpenAI Luna6 High CC: continue the initial S03 implementation under
[cc-prompt.md](cc-prompt.md), [plan](slice-plan.md) and [ledger](ledger.md).
This is the first preserved follow-up, issued2026-12-26 during initial
implementation before a returned candidate or freeze. Initial focused tests
are green but incomplete; the lead's debug01 preview supplies discriminating
missing positions. Current substantive correction count remains0/5. This
supplement does not accept any row, extend scope or waive the final gates.

## Intake and source context

Required-full before affected edits: this supplement and current slice plan/
ledger; initial prompt remains binding and preserved. Required affected source
sections are the actual functions below, including their state restoration and
call sites. Retain the initial required reading and intake record in
`artifacts/cc-execution.md`; do not describe new reads as preceding old edits.

Lead's preliminary snapshot is task `target/p21-lead/s03/preview1`, a debug01
diagnostic preview before the latest rigid annotation lowering refresh. Inputs
are under `export/target/p21-lead/{factories,extra,lifetime,compose}/inputs`.
Inspect the specific complete inputs and corresponding raw observations/logs;
this snapshot is not a coherent final acceptance candidate. Preserve it and
recheck current bytes. CDC independently read the named input bodies and compose
log and matched their obligations to inspected native/JS paths.

All original path/role/build-window restrictions apply. CC owns task source,
tests/Cargo/staging until freeze; lead owns Git/full gates/archive/size/citations.
No source on release/main and no Git mutations. All newly authored helpers,
fixtures, processing and orchestration are Surface Lykn. No Python execution,
Ruby/Fennel/handwritten JS/Node or shell scripts are permitted; existing product
Rust/JS test homes remain authorized. Failed/retried evidence stays retained.

## Required missing positions within RC-01–RC-04

| Snapshot witness | Expected outcome | Preview issue |
| --- | --- | --- |
| factories/branch; extra/skipped-unproved | Reject both incompatible and unproved normal returned-closure arms, even when skipped | Native accepts the selected correct closure and misses the other construction |
| factories/local-wrong; extra/g-context; compose/scalar-result-bad | Relevant ordinary result mismatch rejection | Native loses exact returned-call facts at a local plain bind |
| extra/local-dead; lifetime/skip-local | Relevant skipped input/arity rejection through local aliases | Native local use visitor misses the returned factory result |
| lifetime/nested-false | Relevant rejection of skipped computed returned-call argument | Native host/skipped use visitor does not resolve computed target |
| lifetime/wrong-result | Reject primitive typed bind of proved numeric call as string | JS plain returned call falls outside existing contextual bind recognition |
| compose/phases | Reject bad input after an earlier valid console use | JS loses immutable exact callable fact across an opaque effect |
| extra/greeter | Print `Hi Duncan` | JS loses stable primitive captured parameter evidence |
| factories/g-shadow | Disprove rigid result at the lexical shadow | JS unsupported-let rejection hides the actual scope/result obligation |

CDC's separate `target/p21-cdc/s03/baseline/data/own` witnesses cover the same
bad-arm/local/computed/skip obligations. Continue pairing valid local/alias,
primitive capture and effect controls; include zero/false captures along with
42/text so scalar stability is not confused with truthiness.

## Source-grounded recommended route

1. Native `check_stored_function_uses::visit_local_binding` currently enrolls
   exact annotations and atom aliases, but a plain `(make-step)`/`(capture 42)`
   initializer goes through the conservative unknown branch. Add recognition
   of actually resolved proved returned-function calls, then reuse
   `check_initializer` in the current lexical environment. This supplies local
   call/result evidence to the existing visitor; do not replay a module or
   infer unrelated generic/ordinary values. Preserve local catalog isolation.
   Extend the use visitor's invocation recognition to the proved computed
   target using the common invocation path and complete state/effect handling.
2. Native `infer_if` has selected-path handling plus use-only skipped traversal.
   An expected exact function result adds a construction-result obligation,
   not only an invocation-use obligation. Check both normal closure arms under
   incoming scratch facts against the exact expected Function. Keep actual
   selected result/effects and diagnostic source order, and do not export
   skipped mutation/catalog/flow state. Apply the same distinction in JS;
   unrelated ordinary conditionals retain their existing profile.
3. JS `clearValueFacts` must not erase an immutable proved callable signature
   while invalidating mutable payload evidence. Reuse the existing fixed-slot
   catalog/local exact-function fact rules or preserve those specific facts
   soundly. Do not globally retain abstract generic payloads. Trace plain and
   local exact call recognition into primitive annotated binding checks so a
   proved numeric result cannot satisfy string. Preserve unrelated admission.
4. For exact ordinary factory returns, JS `parseAppliedFunction` currently
   gives primitive keyword parameters null evidence under its old ADT profile.
   Reuse actual declared primitive signature and checked-call obligations for
   the returned-function profile, preserving unknown/mutable distinctions.
   Validate wrong factory arguments as well as the `Hi Duncan` positive.
   Handle existing lexical `let` through its binder/proof machinery in a rigid
   closure, so shadowing is judged by its actual result rather than a new form
   whitelist. No general generic grammar/inference change follows.
5. Keep generic definition proof, capture-instantiation restriction and all
   exact/named-specialization paths coherent. The existing opaque abstract-value
   negatives must still fail. Ordinary immutable exact function values remain
   stable across effects; mutable captured payloads do not become stable.

## Construction count and excluded explorations

`lifetime/call-once` increments a construction counter in the factory body and
then calls the stored result and alias, expecting42,5,1. If the existing
conservative mutable factory-body fence is retained, do not widen it solely to
admit this fixture. The lead explicitly allows a separate factory-argument
counter witness instead: evaluate a counter effect once as an argument to an
otherwise pure proved factory, store its closure, call original/alias twice
and require42,5,1. Preserve the body-mutation fixture as an explicit unsupported
boundary. Do not claim that this alternative proves body-mutation admission.
Construction never invokes the returned closure, and applications must not
reconstruct the factory. This is the existing lifecycle proof, not an S04 API.

`compose/{returned,returned-rigid,no-shadow}` and other exploratory wrappers
remain boundary observations; do not expand returned-factory chains, factory
alias authority or generic composition to force them green. Module-level finite
flow, static finite refinement and terminal-return emission retain the initial
plan's separate dispositions. No syntax, budget or scope expansion is approved.

## Return

Add meaningful product regressions and replay these positions on current native
checked/stripped/Public/browser bytes, with relevant diagnostics and actual
selected values/counts. Retain preview failures, in-flight retries and exact
current source/mirror/CLI identities. Continue toward the initial complete
candidate; announce teaching only after compiler scope stabilizes and freeze
only after final formatting/build/stage/focused checks. Report all RC rows as
proposed evidence; final independent and lead gates remain open.
