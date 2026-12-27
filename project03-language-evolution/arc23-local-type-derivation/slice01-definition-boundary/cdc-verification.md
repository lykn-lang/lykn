# S01 · Independent CDC verification

Accept DB-01 through DB-04 as the bounded investigation and regression
baseline. This accepts neither a compiler repair nor Arc23 or Arc24 delivery.
The lead owns ledger closure and the next assignment.

CDC Sol 6.1 High managed CC Luna 6 High against issued planning `7bbd565b`.
Both used independently staged copies from clean `release/0.6.x` at
`249ab927a73267bea29662f13d9be1403d7aa9cd` in `lang/.worktrees/0.6.x`.
The original three packets came from planning `c47fea8f`, the observer config
from `7bbd565b`. All four prompt digests matched. No source patches, shared
builds, Git writes, fixture edits or extra corpus trials were made.

## Independent row dispositions

| Row | CDC verdict | Evidence and limit |
| --- | --- | --- |
| DB-01 | Accepted | [Definition contract](artifacts/definition-contract.md), all ten definitions and the adopted decisions distinguish unique local proof, retained declaration scheme, missing evidence and contradictions. Parameter/stage/body facts belong to the definition; later uses do not supply them. `isolated` serialises its alias: it lacks a constraining bind call, rather than having no uses. |
| DB-02 | Accepted | [CDC packet](artifacts/cdc-replay.tar.gz) independently rebuilds the observer and stages the ten original sources. Ten checks and forty route records retain command arrays, exits, diagnostics, actual emitted files and runtime results. All input digests and the release binary match; 61 package-file digests agree with CC and release. |
| DB-03 | Accepted | The outcome table below and raw observations separate eligibility, body selection, successful execution and a valid contradiction. Successful outputs were inspected, including numeric zero, nested errors, identity and traces. None alone cannot prove that a callback was skipped. |
| DB-04 | Accepted | Independent comparison matches all forty raw observation records with both CC and history. All sixteen fresh emitted programs match CC byte-for-byte. Four historical generated-name differences are separately explained and retained. [Repair order](artifacts/repair-order.md) separates S02a eligibility from S02b selection; Arc24 retains declaration-polymorphism work. |

## Observations and intended behaviour

N/S mean native checked/stripped compilation. P/B mean Public/browser.
The native check runs once per source, not once per repeated record.

| Original input | Native check; current emission/runtime | Required outcome and owner |
| --- | --- | --- |
| `untyped/compact.lykn` | 0; N/S refuse at 22:32, `intrinsic call has no checked selection`; P/B execute `Some` containing `retries=0`. | Derive the closure's string input from its parameter and Option string result from checked stages; record the selected implementation. S02b. |
| `untyped/annotated.lykn` | 0; all four execute the same `Some` result. | Preserve this explicit exact-signature control. S02b regression. |
| `named-review09final/comparison.lykn` | 1; N/S reject at 55:1, applied-signature `read-retries` is not a checked direct local callable; P/B report lookup argument 1 has no proved type. | Admit a genuinely local definition, check its written string parameter/body and applied return. S02a must first discriminate admission predicates; S02b proves selection and parameter evidence. |
| `named-review09final/fence-6.lykn` | 0; all four execute identical values and traces. | Preserve the typed closure and named call to the saved pipeline. This is a different body from direct `>>=`. |
| `named-review09g/named.lykn` | 0; N/S refuse at 89:9 with missing checked selection; P/B execute the full retry comparison. | Check the operation inside this specific broad `:object` function. Its body still needs proved operands; `:object` supplies no applied Result signature. There is no `:any` control in this corpus. S02b. |
| `inference-review02/isolated.lykn` | 1; all routes reject unresolved `Option.T` at the alias; native 16:15. | Retain the declaration scheme `forall T. Option T` through the immutable alias, even without a constraining bind call. Arc24. |
| `inference-review02/bare.lykn` | 1; same first alias error; native additionally reports an unproved local owner at the later call. | Retain the same scheme at definition. A later call instantiates it independently, not retroactively. Arc24. |
| `inference-review02/typed.lykn` | 0; all four execute `None`. | Preserve explicit `Option number` specialisation and compatible numeric callback. No callback counter exists here. |
| `inference-review02/conflict.lykn` | 1; all routes reject conflicting A: first operand string versus callback input number; native 17:43. | Keep this rejection. The callback result is Option string; that is not the conflicting input slot. |
| `inference-review02/inline.lykn` | 1; native 16:35 rejects outside directly checked bind; P/B report a forbidden frozen-ADT write that is absent from the source. | Instantiate the zero-field scheme from the same-expression callback input. Keep this separate from earlier alias inference. Route the false-write report through its own validation boundary and retain genuine-write controls. |

Five checks accept and five reject. Of forty route observations, sixteen
emit and run with exit 0; twenty-four refuse emission and have no runtime
attempt. Four native refusals follow a successful check; twenty refusals
follow failed checks. All four observer invocations exit 0 because the
observer records refusals as data. Those process exits are not forty passes.

The compact/annotated successes print exactly
`{"tag":"Some","value":"retries=0"}`. Fence 6 on all four routes, and the
broad named reader only on P/B, print four zero Results, the -1/0 and 12/10
bounds errors inside path-bearing configuration errors, and MissingField.
`LVLVLVLVLVLVL` witnesses six lookup/validation pairs and one lookup alone.
The original error identity comparison and two reader comparisons are true;
the final `LVLVLL` witnesses the two high and two missing reader calls.
The saved and direct named programs differ in surrounding forms as well as
return annotation; the current corpus cannot isolate an annotation-only cause.

## Source review and repair boundaries

Source references below are to the pinned release commit above, read from
`lang/.worktrees/0.6.x`, not planning source copies.

Native `analysis/parametric_construction.rs:111-112` collects signatures and
owners; its top-level walk skips function declarations at 248-252, and calls
`check_callable_bodies` at 265. That checker requires a collected signature
at 1791 onward. `infer_expr` at 4673-4693 declines ordinary unannotated
closure signatures outside a typed callback context. These are concrete
paths to inspect for the compact/broad reader gaps, not a universal claim
that skipped code is safe. `infer_fp_call` at 5045 / 5184-5200 obtains the
proved owner, selects its implementation and records the intrinsic identity.
The emitter consumes the map; retain `emitter/forms.rs:8508`'s fatal
missing-selection guard. Do not synthesize a fallback in emission.

The applied comparison fails in `collect_callable_signatures:1643-1660`
before body checking. Its short-circuit condition includes uniqueness,
`callable_name_is_shadowed` and `callable_name_escapes`. Conservative unknown
forms/lexical import handling and the conditional generic-neighbour branch
at 2661 are source-supported candidates. These ten sources do not establish
which predicate fires first. CC corrected the contract to preserve that
uncertainty. S02a's proposed controls in the repair order must separate them
while retaining genuine escaping references and collisions. A valid local
operator can mask an intrinsic; shadowing does not inherently require refusal.

Public and browser share the expansion core through `packages/lang/mod.js`
and `packages/browser/compiler.js`. In `packages/lang/expander-core.js`,
`inferExpression:4371`, the bind arm at 4404-4420, parameter-body checking
around 6290-6330 and `selectedCalls` lowering at 6518 are the checked-input
and selected-operation path. The false-write error instead arises from
`rejectKnownFrozenOuterWrites:3255-3303`, invoked before construction checking
at 6801-6809. Public success does not fill the native map, and a false write
diagnostic cannot be fixed by weakening actual write protection.

S02 must establish definition-local parameter and body facts, one checked
selection per admitted intrinsic identity, matching static decisions in
checked/stripped modes, and the existing exact values/traces. Proposed new
negative tests distinguish wrong owners, fixed/input/result slots, genuinely
unproved stages and real escapes. They were not run in S01. Arc24 owns
singleton scheme preservation and independent instantiation; no general
inference, API, package or Book implementation follows from these findings.

## Replay identity, discrepancies and retained retries

CDC packet SHA-256:
`1779f7a0137063e96d4f348720c3994442eea1dcd4cd6cae2aa0986cb824cb35`.
CC packet SHA-256:
`0182b6f4c25f3a7141355ad2c70ca55b665d6b707be9c5227a34c28d8ca0f5b1`.
Both omit the executable and package tree. Restage those from the pinned
release to replay the unchanged observer against the packet's ten sources.
The record inspector additionally expects the pinned original packets under
`history/` and CC's independently staged peer tree; its original commands
and all result fields are retained in the receipt and JSON.

CDC's full-record comparison has zero differences against history or CC.
All ten source digests match, all repeated checks agree, and all sixteen
fresh emitted files match CC exactly. Twelve emitted files also match
historical bytes. Four historical P/B files for `fence-6` and `named` have
different generated suffixes. The shared process-global `gensymCounter`
(`expander-core.js:55,93-104`) and historical extra predecessor inputs explain
the offset. `alpha.lykn` examines only those four pairs, protects strings,
refuses unsupported comments/templates and verifies a prefix-preserving
bijection over 77 distinct generated identifiers per file; all remaining text
is exact. Original outputs, raw diff, maps and comparisons remain preserved.
There is no global diagnostic/output normalisation.

The receipt retains an initial unsupported helper method syntax, a wrong
assumption about the CC scratch root, and a failed strict historical byte
comparison before the scoped explanation. No fixture or observer reran.
All authored tooling is Lykn; no Python or substitute scripting executed.
Only the permitted CDC packet and two slice records were written here.
