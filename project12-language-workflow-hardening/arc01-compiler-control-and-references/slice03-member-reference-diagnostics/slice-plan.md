# S03 — Member reference diagnostics

Status: closed10/10 at sourcec1b83f64 / Book8fa1a55d; historical preservation
exception explicitly accepted; final planning packet71a11adf pushed/read back;
version2.0;
2026-12-16. Project12 Arc01
Autonomous Mode. S02 closed10/10 with actual CI/publication success and final
planning receipt504a9f93 pushed/read back. Selected CDC OpenAI gpt-6.1-sol high; CC gpt-6-luna high.
No model substitution. Stop after Arc01; no Arc02 work.

Current delivery update supersedes earlier held snapshots below: Duncan
explicitly accepted only initial rejected-render loss, independently assessed
by the fresh CDC. Both exact source CI49954399612 and Book Pages/latest EPUB
49954415822 succeed after FF-only pushes/readbacks at c1b/8fa. All-active-branch
sync and shared planning reconciliation/push/readback011951cf are complete with
full patch/content preservation. Complete own closing packet71a11adf is pushed
and read back; fresh independent assembled arc review and actual accepted-record
publication a506080d are complete, Arc01 closed7/7. Original late intake never becomes
compliant and no missing original rendered bytes are claimed preserved.

## Contract, inspected cause and readiness

D-2609-UNUS/DX05: reading person:name uses the actual person receiver. Keep
property names out of lexical references, preserve nearest existing lexical
scope and genuine unused/shadowing diagnostics, with identical runtime output.
Cover chained/method/computed/supported optional receiver forms. Broader raw
binding/transformed research populations remain Project07-owned. No new ADT,
reader, dependency/config/stager, application/renderer/Chapter39 or generic
scope-analysis rewrite. Do not suppress warnings by exporting/prefixing the
subject receiver or globally disabling the diagnostic.

CDC inspected source97e959a4 in /private/tmp/lykn-p12-a01-source,
codex/p12-a01-source: analysis/mod.rs Analyze::track_scope (365–643),
track_references_in_expr (825–847), scope.rs ScopeTracker introduce/reference/
exit/collect plus existing scope tests; codegen/names.rs emit_atom and
emit_member_chain (404–444); sexpr.rs as_atom/atom_parts/as_form_head
(403–439); classifier dispatch and classify_expr (980–1028); emitter's
resolution-aware js interop dispatch and emit_js_interop (3202–3278).
Queries covered every track_references_in_expr caller, member/colon/namespace
handling in these owners, existing colon/get/some-threading tests, native CLI
compile/check entrypoints and warning consumers, public lang and browser APIs.
No public unused-binding analyzer exists in those APIs: runtime parity there
is required, warning parity is not claimed.

The inspected native walker passes the entire atom person:name to exact-name
ScopeTracker::reference, so person remains unused. Codegen splits the receiver
from properties. Reuse nearest-scope reference lookup; project the receiver
only at actual member-read/call positions. Preserve resolution-aware form-head
dispatch: js:typeof/call/bind/eval/eq are syntax heads, but a value-position
js:field or unknown js:method fallback can be an actual member read/call.
kernel: escapes likewise are syntax heads. Do not blanket-ignore prefixes or
split every property segment into references. A small shared private head/use
adapter is preferable to a new recursive binding grammar.

Native KernelPassthrough currently does no reference tracking. Standalone
member atoms and computed get operands need a bounded read adapter where
necessary; do not turn all kernel structural/binding slots into references.
Existing Func/Fn/Lambda/Let scopes already use ScopeTracker; demonstrate that
an inner receiver marks only the nearest binding while the outer unused and
shadowing warnings remain. HashMap warning order is not an oracle: inspect
names/spans/counts. Do not silently claim the wider P07 raw-binding population.

CDC independently replayed the exact retained member-reference.lykn using
integrated S01d1680619: compile exit0 emits unused person at1:1; execution
prints Ada. Repeated on exact S02 input97e959a4 with the same red result.
Actual lykn check reports ok (2 forms), no warning. Inspection of
compile.rs check_strict and compile_source_inner confirms successful check
drops warnings while compile prints them. S03's Book CLI diagnostic therefore
uses real lykn compile; no CLI behavior expansion is needed.

Book38061f2e in /private/tmp/lykn-p12-a01-book, codex/p12-a01-book: CDC read
both complete chapter12 lessons and all574 lines of chapter30 CLI (bounded
reads), plus Book AGENTS/Makefile/config. Exact mandatory files:
src/part3/chapter12/1-colon-syntax.md,
src/part3/chapter12/2-get.md,
src/part6/chapter30/4-lykn-cli.md. Preserve the explicit host-example rationale,
useful existing lessons, long unrelated plugin section and navigation. Chapter33
is conditional only if a changed compiler explanation actually requires it.

Applied guidance: Rust AP-02/06 borrowed/private invariants and AP-05 explicit
role dispatch; existing lexical grammar rather than a second walker. JS/Deno
testing ID-01–04 requires awaited real route execution and explicit permissions.
Testing proportionate proof requires real positive plus property/unused/shadow
negatives, not a warning snapshot alone. Lykn philosophy keeps ordinary user
workflows on lykn and generated outputs under target. No new resource or
concurrency design is needed. The complete prompt carries intake, executable
recipe, exact ownership and gates; no unresolved semantic choice is delegated.

## Delivery and assignment

Source input97e959a45bef05baa45c78f06f752f09a44f8e8f and Book input
38061f2eae7391f39743f17a2e896d40acf919b3 must be revalidated clean after S02
close. CC exclusively owns both task indexes/build outputs only after dispatch,
then yields stable local paired commits to CDC. CDC owns planning, independent
verification and all ref/integration operations. Other worktrees and shared
Project09 planning files/index are protected.

Ten ledger rows govern close: eight source/paired Book/local evidence criteria,
then live lang main/release/0.6.x/planning and Book-main refresh, necessary
rebase/reverification with preservation, FF-only release/0.6.x and Book main,
normal pushes/readbacks and actual CI/Pages/rolling latest EPUB, followed by
planning synchronization/push/readback. No force, merge commit, language package
release or tag. Planning never merges into source. Existing Book publication
authority is resolved; no routine reapproval is needed.

Full make check includes docs; fresh bin/packages, committed citation and
affected delivery/package gates remain required. All changed Book fences use
candidate-local lykn test with repeated --docs and --fence lisp, nonzero actual
counts; native positive/negative/default-strip commands, normal HTML/EPUB,
test-build and rendered context/navigation. Keep warnings/failures/unruns and
render-file versus visual-browser limits. Task-local mdbook/epub0.5.4 and
Mermaid0.17.1, Deno2.9.6/cache and narrow loopback/image network flows are proven.

No Python execution, npm/Node executable or Elixir. Authored helper/script/
validator/JSON/evidence-processing/orchestration/command-construction logic must
be Lykn. No generated JS/maps edits, auto snapshots or weakened gates.
artifacts/cc-evidence.md is the actual intake/command/observation home for
reproducibility; long output stays ignored target/p12-a01/s03/. Close records
are written at actual return/review, not prefilled acceptance.

| Assignment | Date | Predecessor | Reason | Disposition |
| --- | --- | --- | --- | --- |
| cc-prompt.md | 2026-12-16 | accepted paired S02; planning504a9f93 | Bounded receiver reference and paired Book delivery | returned; process noncompliant, preserved |
| cc-prompt-iteration01.md | 2026-12-16 | preserved initial attempt; restart from accepted S02 | Fresh complete read-first execution with CDC-recorded pre-edit checkpoint | returned; technical gates attested, retention requirement breached |
| cc-prompt-iteration02.md | 2026-12-16 | corrected source c1b83f64 / Book2946fd4a | Precise property-chain wording and honest retention inventory | returned; technical wording resolved |
| cc-prompt-iteration03.md | 2026-12-16 | source c1b83f64 / Book5359e91c | Qualify directly affected KernelPassthrough explanation under original conditional chapter33 scope | returned; current executed assignment, independently verified at Book8fa1a55d |

Refinement3/5 complete. Any further real correction uses
preserved numbered prompts; no budget reset.

Fresh independent composition review at c1b/5359 reproduces10 coupled/retained
runtime cases,37/37 changed-union fences and452/452 whole-Book fences with19
existing exclusions. Its complete10-page prose review identified one additional
directly affected statement: classifier.md13 says KernelPassthrough passes
"without analysis", while S03 now inspects standalone/get reads and S02 role
validation also applies. Original S03 prompt makes chapter33 conditional on such
a changed explanation; iteration03 resolves that condition, not a new scope.
The S03 Book set is now4 pages. Rows06/07 reopened for this qualification and
now pass at final8fa; all prior3-page evidence remains valid at its pin.
Unchanged source c1b full proof is retained. No other Book/source finding was
identified in the fresh complete context review. S03-08 remains separately held
for the historical preservation exception; no integration/close is inferred.

Current exact pair: sourcec1b83f6447b218b747432f16ab1e0fb44c5e91d0 /
Book8fa1a55dc674a17c0eeb6069ce3cb2b8faed0199, clean and yielded. CDC's
independent source and current Book gates, native controls and rendered-context
review pass; see cdc-verification.md. Fresh independent CDC has completed
whole-arc technical composition with no remaining technical findings, including
the exact final classifier prose/native/format proof. S03-08's historical
preservation exception still requires explicit Operator disposition. No S03 integration or
close precedes the explicit retention-exception disposition.

Current pause is a required-input boundary, not completion or a paused goal:
all commands have stopped, source/Book mutation and outputs are CDC-owned,
and rows09/10 have not begun. Exact evidence inventory and safe remaining
sequence are in [held state](artifacts/held-state.md). The observations below
retain their original chronology; references to phase1/baselines/pending proof
in those historical sections are superseded by this current-pair status and
the independent verification addenda, never retroactively rewritten as success.

## Iteration01 review and retention exception

Corrected pair c1b83f6447b218b747432f16ab1e0fb44c5e91d0 /
Book2946fd4ac003a2f606b7e668103b4541c0d131fa returned clean. CDC independently
rebuilt c1b and full make check passed1344 library,1763 corpus/94 steps,486
docs. Actual remote refresh found selected targets unchanged at S02. Fresh
independent CDC static review found no source defect in the bounded projection
and confirms the original residual boundary, subject to runtime proof.
It requires clearer chained-property prose in chapter12; iteration02 owns that
one Book correction and affected Book gates, source unchanged.

An additional irreversible preservation breach remains. Iteration01 required:
"Preserve original target/p12-a01/s03 logs/controls/formats. New observations
belong under target/p12-a01/s03/reexecution01/." Its actual normal Book command
instead reused PUBLISH_CONTENT=target/p12-a01/s03/book. CC confirms initial
rejected-attempt HTML/EPUB there were overwritten and no copy was retained.
Known S03 artifact-home inspection finds only the current regenerated EPUB,
original/fresh build logs and current HTML; no original c5 passage copy was
found. Original c5 Book source/5228 source refs, logs/reports/witness remain;
they allow source-level reconstruction, not proof of preserved original rendered
bytes. No speculative recovery search or falsely labelled regeneration follows.

S03-08 stays open. Fresh independent review agrees preservation was breached;
current-pair source/Book/runtime/composition proof will be completed before
surfacing the exact narrow historical exception for Operator disposition. No
S03 close/integration or waiver is assumed. Original reading chronology remains
noncompliant history; the fresh pre-edit checkpoint is separately valid and
does not cure this later retention event.

Current correction homes are unchanged, branches are now
codex/p12-a01-s03-readfirst-source at97e959a4 and
codex/p12-a01-s03-readfirst-book at38061f2e, both clean. Original branches retain
5228bb2c/c5f123d4 and ignored initial logs; no reset/rewrite occurred. Phase1
grants only complete reading/intake evidence; implementation waits for CDC's
committed checkpoint/internal release. All original technical/Book gates remain.

## Initial process nonconformance and corrective disposition

Corrected phase1 checkpoint: fresh selected CC acknowledged full reading,
recovered truncated ranges and independently wrote the source-cited readback
in cc-evidence.md's iteration01 phase1 section. CDC reviewed all that coverage
and the concrete contract against inspected S02 owners, then independently
rechecked both task branches clean at exact97e959a4/38061f2e. CC explicitly
stopped with no source/Book edit/build or old-patch inspection. This evidence
and clean-state review are committed before internal phase2 release; they do
not assert original-attempt compliance or discharge S03-08 by themselves.
Fresh S02 baseline artifacts must now be rebuilt before implementation, with
new reexecution01 logs and initial outputs preserved.

Initial CC returned source5228bb2ce2de92c6d78ca829001e4079d32c1c13 /
Bookc5f123d4a2e793409d74f47735225c942ca82701, clean and locally attested.
It disclosed that required full guide/skill reads and truncation recovery were
incomplete before implementation; written contract readback followed commits.
Later reading/self-review cannot establish original pre-edit compliance.
S03-08 is explicitly unsatisfied, not waived. The initial report was also
misplaced at artifacts/closing-report.md before the canonical slice-root
closing-report.md was supplied; preserve both as actual initial provenance.

Under existing five-pass authority, root confirms fresh approved gpt-6-luna
high/fork-none re-execution from accepted S0297e959a4 / Book38061f2e. Preserve
the original task branches/commits and all logs; switch the same dedicated homes
to new read-first branches without reset/rewrite. Iteration01 will require full
manifest and written source-cited contract on clean S02 inputs, CDC-recorded
intake checkpoint before implementation, independent reevaluation/reimplementation
of both repositories (no wholesale patch replay), and every original gate.
Count the real correction1/5 at dispatch. No scope or criterion is reduced.

CDC independently reviews the corrected pair. Fresh selected CDC arc review
must additionally assess S03-08's corrected-attempt disposition and the residual
boundary before integration; final remote/CI/planning receipts then gate formal
S03/arc closure. Original failure remains noncompliant history, never retroactive
success. No Operator waiver is requested or assumed.

## Residual boundary review — 2026-12-16

Native execution of an initial Book control exposed the existing top-level-if
structural traversal gap. The exact four-line
[reduced witness](artifacts/top-level-if-reference.lykn) is retained because
the receiving owner needs a committed reproducible input rather than an ignored
draft path. CDC independently compiled it with the separate freshly rebuilt
release-home S02 compiler97e959a4: exit0, unused person at1:1 and unused
display-name at2:1; emitted execution exits0. CC's S03 observation removes the
person warning but retains display-name; independent after proof is pending.

The receiver read occurs in the binding initializer and is S03-owned. The
remaining warning concerns a plain identifier read solely inside a top-level
KernelPassthrough if, whose structural traversal was explicitly outside this
member/get projection. S03-01/02 original/nested receiver controls and S03-03
property/nearest tracked shadow/namespace requirements remain unchanged. No
row is softened by using a natural direct-print Book example. Preserve the
initial draft/failure, teach only the concrete validated examples, and do not
claim that all structural reference analysis is repaired. Broader walker work
needs its own explicit assignment.

Concrete receiving queue: Project07 Arc03 ledger UNUS-IF-01 under existing
A3-04/D-2609-UNUS, with the exact witness, source pins and re-entry trigger.
CDC owns that narrow dated receiving/discovery update. The fresh arc reviewer
must assess this boundary and teaching accuracy before Arc01 acceptance; any
actual contradiction with promised S03 rows must be surfaced before close.
