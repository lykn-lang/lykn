# Arc01 — Compiler control flow and references

Status: closed7/7; accepted-record publication a506080d independently confirmed;
version 2.1. All three
slices are closed10/10 with verified remote delivery, sourcec1b83f64 /
Book8fa1a55d and S03 planning packet71a11adf. The Operator explicitly accepted
only the documented historical initial rejected-render loss. Current technical
composition and final assembled arc acceptance pass in the fresh independent
CDC record at planning2df19a2f. No technical/process finding remains.
Initial process noncompliance is preserved, never waived. Governed by the
[project plan](../project-plan.md), [assessment](../artifacts/assessment-and-design.md)
and [arc ledger](ledger.md). Source baseline: `release/0.6.x` at
`c12e0da7373079be16b7f06a6cf45687a486242c`, assigned source home
`/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`.

This current endpoint supersedes historical pending/held snapshots below.
Source CI49954399612 and Book Pages/latest EPUB49954415822 succeed; all-active-
branch synchronization is complete, with every checked-out exact-name GH
counterpart0/0. Planning011951cf preserved23 local patches and four remote
commits; complete S03 packet71a11adf was normally pushed/read back. Original
late intake remains noncompliant and original rendered bytes remain missing.
See [closing report](closing-report.md), [independent verification](cdc-verification.md)
and [retrospective](cdc-retrospective.md). No Arc02 work is authorized.

## Execution authority and current preflight

The [slice-close integration amendment](../project-plan.md#slice-close-integration-amendment--2026-12-16)
supersedes this arc's earlier local-only/no-push endpoint: every slice must check
remote lang main/release/0.6.x/planning and Book main, preserve recovery/foreign
history before necessary authorized rebase, fast-forward paired source into
lang release/0.6.x and Book main, normal push/readback and actual CI/Book
publication, then reconcile/fast-forward planning and normal push/readback.
Duncan corrected lang main to release/0.6.x after the2-versus434 ancestry
preflight, and explicitly approved Book Pages/rolling-EPUB effects. No remaining
Operator target/publication hold; no force, merge commit, tag or language package
release. CDC owns synchronization; root makes no concurrent Git mutations/fetches.
Catch up S01, then finish S02 closure and S03. Wait for CC's stable yield before
ref operations there and reverify any changed integration baseline. Original
local acceptance remains distinct from integration/publication.

The [project's active authority](../project-plan.md#active-arc01-execution-authority--2026-12-16)
records Duncan's complete Arc01-only Autonomous instruction and explicit OpenAI
`gpt-6.1-sol` high CDC / `gpt-6-luna` high CC selection. CDC designs/reviews;
CC implements source and Book; a fresh approved CDC context independently gates
arc composition. No additional roles/models or substitutions are inferred.
The three slices and all corrections/independent checks/local commits/closure/
retrospectives are authorized. Stop before Arc02; the explicit integration and
Book-publication amendment above governs external actions. Five refinement
passes maximum per slice.

Source mutation home is `/private/tmp/lykn-p12-a01-source`, branch
`codex/p12-a01-source`, baseline `c12e0da7373079be16b7f06a6cf45687a486242c`;
Book mutation home `/private/tmp/lykn-p12-a01-book`, `codex/p12-a01-book`,
baseline `28d1e050a36a82c6ee5f4fc3f08737a522fae30d`. CC exclusively owns both
indexes during implementation, yielding stable committed candidates to CDC.
CDC owns Project12 planning; unrelated shared planning edits are preserved.
S01 assignment `slice01-abrupt-tail-completion/cc-prompt.md` is accepted at
source dd3f45ad / Book222035bf, original planning close2cab2701. Its amended
delivery is source d1680619 / Book222035bf with successful remote workflows,
planning receipt09f46da8 pushed. Current executed assignment:
`slice03-member-reference-diagnostics/cc-prompt-iteration03.md`, sourcec1b83f64 /
Book8fa1a55d on new codex/p12-a01-s03-readfirst-source/book branches. Original
S03 branches preserve unaccepted5228bb2c/c5f123d4 and actual late-intake history.
Fresh selected CC completed all reading/readback on clean inputs before
CDC's committed checkpointbeb919e0 released implementation; all technical/Book
gates remained unchanged. Three refinements3/5 are complete. S02 and initial
S03 prompts/candidates remain preserved. Fresh independent arc verification
reproduces the composed runtime/native/Book capability and final formats; its
technical PASS does not waive the preservation requirement or pending delivery.
See [independent arc verification](cdc-verification.md) and S03's
[held inventory](slice03-member-reference-diagnostics/artifacts/held-state.md).
Candidate acceptance is distinct from integration/release. Later slice
baselines are the paired accepted predecessor commits, revalidated at handoff.

All Book files in the slice map are mandatory inspected delivery surfaces;
conditional wording is resolved during each source-grounded opening. S02 also
needs chapter6 as already mapped. The roadmap's chapter30 compiler CLI lesson
is delivered in S03. No source-only acceptance. Normal HTML/EPUB, changed fences,
expected negatives and actual commands retain their gates even if infrastructure
is unavailable. No Python execution is permitted.

## Capability and boundary

Supported exceptional exits produce valid executable code, a non-tail try guard
is admitted as a statement, and using a member receiver counts as a lexical use.
Deliver fixes, discriminating native/public tests, relevant guide corrections
and paired Book lessons. This is the first usable project increment.

Own only the mapped JSCF abrupt-tail/value-match and UNUS receiver populations;
reduce any further related specimen before expanding. Project07 retains wider
constructor/control and research-binding findings. Project03 completion/checked
exit, binding/hygiene and ADT policies remain authoritative where used. Preserve
maintenance #12 implicit try tails and #13 statement-only anonymous bodies.
Genuine consumed no-else `if` remains rejected under D-2608-W2HF. Do not change
keyword mapping, ADT coverage, return types to disguise errors or generated JS.

## Slice map

Book paths are in the separate Book repo at the project-pinned revision. Each
row delivers code/tests/guidance and its Book update together.

| Planned slice | Source and useful result | Discriminating acceptance | Required Lykn Book delivery |
| --- | --- | --- | --- |
| `slice01-abrupt-tail-completion` | D-2609-JSCF / DX04: `crates/lykn-lang/src/emitter/forms.rs` and maintained public equivalent; preserve abrupt completion before result binding/check wrapping, including the already recorded throwing value-match fallback | Real caller catches the identical original Error; default/stripped and typed/any/postcondition controls execute; successful match arm executes when fallback throws; no `const = throw`/`return throw`; ordinary return checks and effects remain correct | `src/part2/chapter7/1-func.md`, `src/part2/chapter8/1-contracts.md`, `src/part2/chapter8/5-strip-assertions.md`, `src/part2/chapter9/5-exceptions.md`: concrete typed exit, caller observation and checked/stripped behavior. Update `src/part7/chapter33/4-three-phases.md` where compiler explanation changes |
| `slice02-try-guard-roles` | D-2612-TGRD / DX03: `classifier/forms.rs` role traversal and maintained JS classifier path; walk try body/catch/finally with the actual statement/result-tail roles | Original true input returns true; false input is caught and returns false; guard effects once; non-tail guards in relevant catch/finally controls; true consumed no-else negative; existing tail-try/anonymous-body regression suites still pass | `src/part2/chapter9/5-exceptions.md`, `src/part2/chapter6/5-conditional.md`, `src/part7/chapter33/2-classifier.md`: explain non-tail guard versus consumed value with success and honest rejection examples |
| `slice03-member-reference-diagnostics` | D-2609-UNUS / DX05: `analysis/mod.rs`, `analysis/scope.rs` and applicable public analysis; resolve actual receiver binding without treating property names as variable uses | Original person:name prints Ada without false warning; nested/method/computed/optional supported receiver shapes, lexical shadowing, genuinely unused binding and same-spelled property negative; runtime output unchanged | `src/part3/chapter12/1-colon-syntax.md`, `src/part3/chapter12/2-get.md`, `src/part6/chapter30/4-lykn-cli.md`: show member access as use and a genuinely unused diagnostic; describe compiler internals in chapter33 only if changed |

S01 and S02 share completion infrastructure: serialize their edits and refresh
the baseline between them. S03 can be detailed independently but shares analysis
files with active compiler work. No whole Project03/07 closure is a prerequisite;
consume only the exact accepted mechanisms actually needed. If S01's completion
repair exceeds one context, split default/stripped or match adaptation by real
dependency and preserve the single observable abrupt-exit contract.

## Implementation and acceptance shape

S01 bubble-up (2026-12-16): its native Book controls exposed a legacy
statement-try catch child emitted with generic Value roles. The no-else
top-level catch guard is not intrinsically consumed. S02's already-approved
statement/result-role repair must therefore cover `emitter/forms.rs`
`emit_kernel_children`/try-clause grammar adaptation as well as
`classifier/forms.rs` sequence traversal. This is the same try/catch/finally
contract, not a new compiler population. Test statement-top-level catch/finally
and function-result try tails distinctly; revisit S01's explicit-else Book
catch examples after corrected admission. Preserve the original failure and
CC's provisional interpretation in S01 evidence and CDC's correction in its
verification. No parent-scope or roadmap change is required.

Reuse existing role/completion and lexical binding machinery rather than adding
another recursive special-case walker. The audit points to try's inherited
consumed role and exact-atom reference tracking; those are inspected causes,
not accepted fixes. Before dispatch determine the public equivalent's actual
behavior and own backend parity explicitly. Build fresh embedded/delivered
payloads for tests that use those routes; source presence alone is insufficient.

Extend existing `test/forms/tail-try_test.lykn`,
`test/fixtures/tail-try-contract/`, compiler emitter/classifier/scope tests and public
`test/forms/try-catch.test.js`, `test/forms/throw.test.js` plus relevant surface
tests. Confirm filenames at slice opening rather than creating a duplicate
harness. Run focused checks then source `make check` and applicable package/
citation gates. Real thrown identity, evaluation order and checks are the oracle,
not a generated-text snapshot alone.

Every slice has a Book ledger row and the project's changed-fence/command,
rendered-context and HTML/EPUB obligations. Pin paired source/Book revisions and
independent reviewer before dispatch. No source or Book candidate is issued by
this plan. Use Lykn for authored helpers; no Python execution is permitted.

Arc composition replays all three original reproducers plus ordinary returns,
true consumed-if rejection, normal unused warnings and throw/catch/finally effects
on the same accepted compiler build. Retain independently verified Book passages
and remaining broader-discovery owners before closing this arc.

## Version history

- 2026-12-16 v2.1: Fresh independent CDC confirms actual remote planning
  a506080d5ad206b652cb23e1cc679ea57cbddc49 contains the accepted verification/
  status packet, with exact product refs unchanged. All seven arc/thirty child
  rows are definitively closed; no acceptance or delivery gate remains. Publish
  this concluding receipt normally and stop before Arc02.

- 2026-12-16 v2.0: Fresh independent CDC accepts all seven arc obligations and
  all thirty child rows at assembly2df19a2f, with live source/Book/planning and
  all six hosted receipts independently reconciled. Corrected stale C05 pending-
  Operator note; documented loss was explicitly accepted. Final accepted-record
  normal publication/readback remains the receipt step. Stop before Arc02.

- 2026-12-16 v1.9: S03 closes10/10 at c1b/8fa with successful exact-SHA source
  CI, public Book Pages/latest EPUB and complete planning packet71a11adf.
  Operator explicitly accepted the documented historical initial-render loss;
  fresh independent CDC assessed it without retroactive intake compliance.
  All-active-branch synchronization preserves local-only/detached/foreign work;
  planning reconciliation retains23 local patches plus remote P13/P14. All
  three slices and actual technical composition are ready for final independent
  assembled arc review. Roadmap capability/remaining owners are unchanged.

- 2026-12-16 v1.8: Completed S03 corrected source and three Book refinements,
  including the original conditional classifier-page obligation. Rows01–07
  and actual independent arc composition pass at c1b/8fa, with37 changed and452
  whole-Book selected fences/19 existing exclusions and fresh final formats.
  Initial late intake remains noncompliant; exact rejected initial rendered
  HTML/EPUB were overwritten despite explicit preservation. S03-08 awaits
  Operator disposition of that precise historical evidence loss. No S03
  integration/publication/formal close or Arc02 work occurred.

- 2026-12-16 v1.7: S03 initial CC disclosed incomplete pre-edit full reading
  and late written readback; S03-08 remains unsatisfied. Preserve its5228bb2c /
  c5f123d4 pair and exact chronology, then execute fresh approved read-first
  iteration01 from accepted S02 on new branches with a CDC-recorded pre-edit
  checkpoint, full reimplementation/gates and fresh independent arc assessment.
  No waiver, scope reduction or budget reset. Concrete UNUS-IF-01 residual is
  received under P07 A3-04; original S03 controls stay unchanged.

Composition preflight, 2026-12-16: while S03 CC owned its task trees, CDC used
the separate stable integrated release/Book-main homes at source97e959a4 /
Book38061f2e to run Book AGENTS' whole src/lisp gate. Exit0:182 generated
test files,449 selected blocks passed,0 failed,19 reported skipped.
Skip provenance: doctest.rs testable_count excludes explicit skip/fragment
annotations; a complete src query finds16 lisp,skip and3 lisp,fragment blocks,
outside the Arc01 changed pages. No new skip annotation was introduced.
The AGENTS
warning that stale examples are expected to fail is historical; this actual
population passed. Log: Book-main target/p12-a01/s02-integration/whole-book-baseline.log.
The final independent S03/arc sweep must retain actual selection/skips and
changed-page/native/format gates; this pre-S03 observation is not whole-arc
acceptance or a claim that all Book commands/runtime/human edition gates passed.

- 2026-12-16 v1.6: S02 independently closes10/10 after one canonical-grammar
  refinement, source97e959a4 / Book38061f2e, actual CI/publication success and
  normal planning synchronization. S03 full source-grounded open set prepared;
  formal issuance follows the published close receipt. Arc composition open.

- 2026-12-16 delivery follow-through: S01 closes10/10 at remote source
  d168061974993091fbe3a6ed19a96a2b2da74eac and Book222035bf, both actual
  CI/publication success. Rebased-source full gate,9/9 focused and16/16 Book
  selectors passed. Planning histories reconciled/pushed ace823c7 with51 old
  local patches retained and foreign files preserved; see S01 CDC addendum.
  S02 refinement01 removes duplicate catch grammar through the existing
  lexical_regions projection, within the original reuse contract (pass1/5).

- 2026-12-16 v1.4: Operator amended per-slice delivery to verified remote
  release/0.6.x, Book-main publication and planning synchronization, correcting
  initial lang-main wording. Added C06/C07 and two rows per affected slice;
  original local acceptance remains distinct and CDC now owns synchronization.

- 2026-12-16 v1.3: Opened S02 with complete native classifier/emitter role
  recipe, maintained-route and nested consumed negatives, six paired Book
  pages including the explicit S01 receiving obligation, and proven tool
  versions/permission requirements. Contract and endpoint unchanged.

- 2026-12-16 v1.2: S01 independently closed8/8 at source dd3f45ad /
  Book222035bf. Native Book execution refined S02's source recipe to include
  the existing legacy emitter try/catch roles; original contract/owners and
  independent arc composition obligations remain intact.

- 2026-12-16 v1.1: Opened S01 and recorded Operator-approved Arc01 Autonomous
  staffing, dedicated source/Book branches, local candidate delivery state,
  mutation ownership, independent composition and stop endpoint.

- 2026-12-16 v1.0: Mapped three compiler delivery slices with bounded historical
  ownership and mandatory paired Book updates; all acceptance open.
