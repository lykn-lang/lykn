# S01 · Definition contract and CC replay

## Contract

Source baseline: release/0.6.x, 249ab927a73267bea29662f13d9be1403d7aa9cd.
These are observations of that release and proposed repair boundaries, not
acceptance of a repair. Historical inputs and observations are from planning
c47fea8f; the observer configuration is from issued 7bbd565b. The replay packet
keeps the historical records separate from fresh results.

A local proof is a unique static type or operation obtained from the written
definition and already established lexical facts. An annotation supplies a
contract, a typed parameter supplies its declared type, a stage supplies its
checked signature, and a body must establish the promised result. A saved
closure is checked when defined. Passing it later cannot supply its missing
facts. An explicit broad :object contract promises only an object.

A declared scheme retains the quantifiers of a declaration. In particular,
Option:None is a single immutable value with scheme forall T. Option T.
An immutable alias retains that scheme, and each use instantiates it
independently. An explicitly specialised alias remains fixed. No generalisation
of arbitrary expressions or mutable storage follows from this rule.

Insufficient evidence leaves a required slot or owner unproved. Report the
earliest definition or expression and the missing fact. A contradictory
specialisation, callback input or result is a conflict, with both slots
identified. Reject before emission. An inline constructor may be instantiated
from the checked callback in the same expression. A later call cannot
retroactively type an earlier binding.

## Ten source decisions

N/S are native checked and stripped emission. P/B are Public and browser.
A check is counted once per source. A refusal has no runtime observation.
Full diagnostics, commands, emitted files and stdout are in the packet.
The named groups retain the original spelling and source positions.

| Source | Required outcome | Native check | N/S actual | P/B actual |
| --- | --- | --- | --- | --- |
| untyped/compact | Derive the typed lambda's string input and Option string result from lookup and describe; select join-option. | 0 | Both refuse at 22:32, intrinsic call has no checked selection. | Both execute Some retries=0. |
| untyped/annotated | Explicit function type fixes the same result and owner. | 0 | Both execute Some retries=0. | Both execute the same. |
| named-review09final/comparison | Applied named return and key establish the same selection as the saved reader. | 1 | Both reject at 55:1, applied-signature function read-retries is not a checked direct local callable. | Both reject, argument 1 to lookup has no proved type. |
| named-review09final/fence-6 | Typed read-now and named read-retries calling the saved pipeline agree. | 0 | Both execute. | Both execute. |
| named-review09g/named | Broad :object return is a control. The body still needs its own >>= selection. | 0 | Both refuse at 89:9, intrinsic call has no checked selection. | Both execute. |
| inference-review02/isolated | Preserve the declared scheme at the alias without a constraining bind call. | 1 | Both reject at 16:15, cannot infer Option.T from this constructor. | Both reject unresolved Option.T. |
| inference-review02/bare | Same alias with a later bind call; later use must not type its definition. | 1 | Both reject at 16:15, followed by unproved local owner at 17:31. | Both reject unresolved Option.T. |
| inference-review02/typed | Explicit Option number is compatible with the numeric callback. | 0 | Both execute None. | Both execute None. |
| inference-review02/conflict | Explicit Option string conflicts with the numeric callback. | 1 | Both reject at 17:43, A is string versus number. | Both reject conflicting A, argument 1 string and argument 2 number. |
| inference-review02/inline | Instantiate None from the callback in the same expression. | 1 | Both reject at 16:35, generic owner values and constructor aliases are not supported outside a directly checked bind. | Both reject with a false frozen-ADT direct-write diagnostic. No write appears in the source. |

For fence-6, all four routes produce four Ok 0 values. For named.lykn,
only Public and browser execute and produce the same trace. Both programs
report
InvalidValue retries with BelowMinimum -1/0 and AboveMaximum 12/10,
then MissingField retries. The trace LVLVLVLVLVLVL records six lookup /
validation pairs and a final lookup alone. The identity and two reader
comparisons print true. LVLVLL records two successful lookups and validations
and two missing lookups without validation. The missing result alone in the
lookup controls cannot establish callback counts. The compact control has no
effect trace and its JS output proves only its observed result.

## Source boundary

All source paths below refer to release/0.6.x at the baseline above.

- crates/lykn-cli/src/compile.rs:122–138, 310–325 and 677: check uses
  analyze_source / prepare_source; compilation emits the analyzed unit.
  crates/lykn-lang/src/analysis/parametric_construction.rs:111–112, 248–267
  collects signatures and owners, skips function declarations in the
  top-level execution walk and invokes check_callable_bodies. infer_expr at
  4641 dispatches intrinsic calls to infer_fp_call. record_fp_call at
  5021 keys selection by intrinsic identity; infer_fp_call at 5184–5200
  selects the owner and records the implementation. A successful check is
  insufficient if the body never reaches that path.
- crates/lykn-lang/src/emitter/mod.rs:94 copies unit.fp_calls into the
  emitter context. crates/lykn-lang/src/emitter/forms.rs:8500–8525,
  emit_fp_call, requires the recorded identity and capture. Keep its fatal
  missing-selection guard. The observed native check/emit split locates a
  missing selection, without proving that every unvisited expression is safe.
- The applied named comparison fails earlier at collect_callable_signatures,
  parametric_construction.rs:1643–1660. The admission condition short-circuits
  uniqueness, callable_name_is_shadowed and callable_name_escapes. The ten
  sources do not isolate which predicate fires first. Source-supported
  candidates include the shadow check's conservative treatment of
  unrecognised forms (including the lexical import representation) and the
  generic-neighbour branch of callable_name_escapes (2616, 2661–2695), whose
  exception flag is set for an applied function return. These are candidates
  for S02a to discriminate, not confirmed fixture causes. The :object case
  does not exercise the same applied contract.
- packages/lang/mod.js:24 and packages/browser/compiler.js:12 both use
  read/expand/compile with the same options. packages/lang/expander-core.js
  checkParametricConstruction (3610), inferExpression (4371), the >>= arm
  (4404–4420), callable-body processing (6290–6330) and selectedCalls
  lowering (6518) supply the Public/browser path. The inline false-write
  error arises separately in rejectKnownFrozenOuterWrites (3255–3303),
  invoked at 6801–6809 before construction checking. Its directOwnerValue /
  rejectWrite traversal is a distinct boundary. Preserve genuine writes
  rejection. Do not treat Public success on compact as native proof.

## Proposed S02 boundary

S02a should hold the direct numeric producer fixed while varying the generic
neighbour and lexical FP import independently and together. Add genuine
non-call reference and colliding local binding controls, then vary only the
applied versus broad declaration in one retry program. Record the earliest
diagnostic before changing eligibility. Inspect each neighbour reference in
its lexical role before treating it as harmless.

S02b should check the named body and typed closure
from their own written parameter and lexical owner/implementation evidence;
record exactly one selection per intrinsic identity before emission. Check
the declared result when applied, and keep broad :object broad. The saved
pipeline and explicitly typed control remain successful. Compare native check,
checked and stripped emission, and Public/browser results on the exact named,
comparison, compact and annotated sources. Assert the existing zero,
negative, high, missing, identity and once-only traces where present. For
new S02 negative tests require conflicting owner/input/result and real callable
escape to reject at checking, with source spans. A valid local operator that
masks the intrinsic follows ordinary callable semantics. Test shadowing for
both valid and conflicting calls;
preserve emitter failure for an internal missing-selection invariant.
Resolve the same call in a typed closure and named body without later-use
proof. Recheck stripped mode has identical static decisions. S02 owns local
selection and checked-input parity for these readers. Do not infer a general
polymorphic-value implementation from this repair.

The singleton scheme/alias and inline instantiation observations require
separate later work. Arc24 owns polymorphic value preservation, independent
instantiation in either order, aliases, singleton identity, invalid calls
and specialisation conflicts. Route the false write to the Public/browser
owner with a genuine-write negative control. S02 does not claim those
repairs or API, package or Book acceptance. The Book fragment remains
illustrative until a verified named form is runnable.

## Evidence and limits

The four packet SHA-256 values matched the issued prompt. The copied binary
SHA-256 is 546af46468b125fa1e13d25f9f68ee6c43a88131ac79bb3b922b59f020fe0960,
matching the release receipt. The release build tree was copied, not rebuilt.
The unchanged observe.lykn was compiled with candidate-lykn; its unused
command binding warning remains. Deno 2.9.6, Lykn 0.6.0.

Four observer invocations exited 0. Ten distinct native checks: five accepted,
five rejected. Forty route records: sixteen emitted and ran successfully,
twenty-four refused, with no runtime attempted. Four native route refusals
followed successful checks (compact and named). The remaining twenty
refusals follow rejected checks. Comparing the check, emission status and
diagnostic, and runtime status/stdout/stderr fields with the selected
historical records gave 40 matches, zero differences. Historical evidence
is not a fresh run. The observer does not prove general soundness or
callback counts absent explicit traces. The Public and browser routes share
the same compiler implementation.

The packet contains raw fresh observations, emitted JavaScript and inputs,
separate historical observation files, observer and configuration, input
hashes, versions and comparison helper and log. It excludes the binary and
built packages. The initial comparison helper failed on a null run record;
the corrected helper guards rejected runs. No observer or fixture was
changed. CDC must independently reproduce the results and decide each row.
