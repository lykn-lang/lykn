# Independent design verification · Arc03 S02

2026-12-20. Reviewer context `/root/pt02_cdc`, requested Sol 6.1/high,
under the recorded Autonomous Mode assignment. Luna authored the original
design return; the primary arbiter integrated syntax, controls and delivery.
This reviewer authored the independent release replay and inspected the
integrated proposal separately. No production or canonical edits by reviewer.

**Verdict: ready for Operator discussion; no unresolved material design-review
finding.** The four S02 research criteria are met by the reviewed proposal.
This is not approval to adopt the language syntax, implement it, open S03,
or claim current generic support. The Operator's language decision remains
explicit. PT-02 can be recorded as the reviewed research contract, provided
its evidence states this decision boundary. PT-03–07 remain open.

## Candidate and coverage

Reviewed planning commit `9fb8ee0c8dafa119c6ecf403b953b8b1b2893dc2`.
Compiler evidence is pinned to release `c2fdff160fb5e300373de03630dc3b5181bb5b9a`
and Book `262e1d3e703366db39dd9feee9a5483d8db22d72`.
Read the full S02 plan, prompt, four-row ledger, original proposed close,
and every substantive integrated Markdown artifact: [contract](artifacts/contract.md),
[matrix](artifacts/construction-matrix.md), [delivery](artifacts/delivery.md),
[precedents](artifacts/precedents.md), [release controls](artifacts/release-controls.md)
and [independent replay](artifacts/independent/replay.md).
Inspected the commit's changed-file inventory, Discovery Register routing and
Arc04 receiving ledger, and compared the parent PT rows against the handoff.

The closing report at this pin is expressly the historical CC proposal.
The arbiter's announced current-status header, final row updates and parent
roll-up are still to be integrated. This verdict covers the design/evidence
candidate above; it does not claim those administrative updates already exist.

## Row walk

Opening population: four rows, TC-01–04; none silently removed or marked
no-op. No slice criterion needs deferral; later implementation and broader
type-system obligations are separately named below.

| Row | Research disposition | Independent basis |
| --- | --- | --- |
| TC-01 | done, reproduced by review and release execution | Compared the proposed list head/type slots with actual native and Public classifiers and real old-syntax controls. Consulted the official Typed Racket, Rust and Gleam references linked in precedents; the claims support comparisons without importing their entire semantics. The proposal preserves value constructor arity, grouping, destructuring and ordinary `the` calls. Diagnostic locations and malformed-return migration are explicit. |
| TC-02 | done, reproduced by full contract review | Checked binder introduction by declaration/slot, exact source spelling, duplicate/reserved-name rejection, lexical shadowing and no implicit declaration capture. Checked proper-type kind, exact arity, full applications, simultaneous identity-based substitution, alpha-renaming, nested applications and regular self-recursion. Changing/swapped recursion, mutual recursion, higher kinds/ranks and refinements are explicitly excluded. |
| TC-03 | done, reproduced by 24-cell review | Walked Some, None, Ok and Err through all six columns. Present payloads constrain only their declared slots; context or another normal alternative supplies missing slots. Contradictions precede holes, holes report in declaration order, and completed bindings are not retroactively generalized. Nested missing arguments, all-None joins, throws, fresh explicit dynamic construction and invariant reuse are distinguished. No cell defaults a hole to any. These are proposed oracles, not executed generic features. |
| TC-04 | done, reproduced by counterexample review | Followed same-spelling owners, alias invariance, fresh construction versus completed bindings, normal-exit joins, one erased singleton per evaluated owner, separate evaluations, unknown inputs and payload writes. Delivery separates owner coverage from current payload validity, requires validated reconstruction, and names callable/effect/module/Book/Guide receiving duties without claiming them completed. |

## Retained execution evidence and fresh checks

The earlier independent replay ran all 23 original fixtures plus four
reviewer-authored negatives against the real integrated release, with native
check, checked/stripped compile and execution, and strict Public compile and
execution. See the [replay record](artifacts/independent/replay.md),
[main results](artifacts/independent/replay.json) and
[additional results](artifacts/independent/supplemental.json).
At this review, `cmp` confirmed both imported result files are byte-identical
to this reviewer's original observations. Source pin, runtime, inputs and
acceptance claims are unchanged, so these are retained independently reproduced
results, not relabelled fresh runs. No new generic runtime was invented.

The discriminating results remain: native silently drops list return
annotations; Public emits an undefined-name tagged-object fallback. Active
named annotations reject wrong owners/unbranded objects while active lists
do not. Primitive negatives separate native and Public behavior. Stripping
removes the named runtime guard. D-2612-RLST and Arc04 PA-01/03/04 now preserve
the migration decision and required replay. The failed quote control is
honestly reported, not counted as a successful data control.

Fresh static checks inspected the exact source branches for that divergence,
the full integrated contract, matrix and receiver rows, and the external
primary references. `git ls-tree` at the Book pin confirmed all eight named
Book paths in delivery exist. No production suite, render or compiler build
was rerun: this slice changed planning artifacts, and no implementation or
teaching delivery is claimed. The same-line annotation census is explicitly
limited; it is not a parsed compatibility proof for external consumers.

## Bubble-up and remaining gates

PT-02 has a coherent reviewed recommendation: declaration-local proper-type
binders, list applications only in established type slots, typed bind as the
explicit complete-instance surface, erased nominal owners, invariant existing
instances and deterministic local constraint solving. There is no serious
syntax conflict requiring a competing proposal before Operator discussion.

Preserve these distinct receiving gates:

- PT-03 and PT-05: S03 callable signatures, abstract body checking, independent
  call instantiation, callback relationships, constraints and gradual rules.
- PT-06: S03 callable expectations and PA-05 real two-compiler matrix replay;
  the present matrix does not independently complete the full parent row.
- PT-07: S03/S04 effect/validation precision, PA-06 mutable-alias and foreign
  writes, and PA-07/PG module/erasure proof. Owner tokens alone prove no argument.
- PT-04: S04 concrete Project03 receiving scopes, interface/version decisions
  and composed implementation acceptance. Project11 PA/PG ledgers are not
  themselves completed Project03 assignments.
- All PA/PG/RP implementation, optional-package, strict declaration, actual
  emission and import/re-export identity checks remain open. Receiving slices
  must pair feature and Book authors/reviewers, test both compiler routes and
  runtime modes, inspect diagnostics, render HTML/EPUB and review readability.

The existing S03/S04 breakdown accommodates these findings; no structural arc
rescope is required by this review. Update the current close and arc evidence
to carry the reviewed proposal and D-2612-RLST. Keep the historical CC return
intact under its original status. Do not advance beyond the authorized S02
endpoint or describe this review as the Operator's language approval.
