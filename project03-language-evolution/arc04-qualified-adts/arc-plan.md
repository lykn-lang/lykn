---
project: project03-language-evolution
arc: arc04-qualified-adts
status: active
version: "2.24"
related: [arc05-binding-semantics-and-hygienic-emission, arc06-adt-modules-and-library-integration, project07-core-library-research]
---

# Qualified ADTs

## Exported-type regression owner — 2026-12-13

[GitHub #9](https://github.com/lykn-lang/lykn/issues/9) reports missing field
bindings for an exported local type, still reproduced at source2d0470ea in the
issue. [Project08 Slice03](../../project08-maintenance/slice03-exported-adt-pattern-bindings/slice-plan.md)
owns that exact same-module correctness result. Coordinate owner/case and
Arc06 consumer changes, but do not defer this fix behind the full nominal or
imported-ADT feature. S02's NPAT/ZVAR acceptance is preserved and is not proof
that this export-wrapper witness passed. This routing opens no implementation.

## Current v2.0 scope and authority

2026-12-19. [S13](slice13-trusted-initialization-purity/slice-plan.md)
is active through [private release and Book composition](slice13-trusted-initialization-purity/artifacts/release-composition.md).
The published S12 close stands. The separate bundling decision, optimized
lesson and promotion remain held. [Project11's type contract](../../project11-adt-research/arc03-parametric-type-contract/arc-plan.md)
uses the current local owner and mutable-payload semantics. Its generic
compiler work requires receiving scopes after contract review.

2026-12-17. [S12 is published and verified](slice12-public-adt-exports-and-declarations/closing-report.md)
at compiler `89b1ad72` and Book `56ccd982`. The
[promotion receipt](slice12-public-adt-exports-and-declarations/artifacts/promotion.md)
records all compiler jobs and the live Book. Explicit public export
and declaration staging include the verified S11 local use-triggered
source prerequisites. Broader S11 default activation and Book migration,
S13 trusted initialization, and Arc06 imported-owner work keep their scope.

2026-12-17. [S10's bounded handoff to S11](slice10-typed-boundary-prerequisites/closing-report.md)
is independently verified at published compiler `538b90af` and Book
`37cf4340`. The [promotion receipt](slice10-typed-boundary-prerequisites/artifacts/d28-promotion.md)
records hosted compiler CI and the deployed Book. Arc04 retains the deferred
TB-02 geometries, with re-entry when a subsequent slice has an exact
dependency on a held shape.

2026-12-17. Duncan authorized [S14](slice14-generator-iterator-typed-discard/slice-plan.md)
for one fixed typed positional discard in the existing one-selection
generator iterator path. Independent validation accepted
[`2872d6a5`](slice14-generator-iterator-typed-discard/artifacts/generator-iterator-typed-discard-delivery.md)
and closed that specific TB-02 residual on its task branch. The
original S10 close and S11 activation handoff remain authoritative.

S14 was subsequently published at
[`16b2ff53`](slice14-generator-iterator-typed-discard/artifacts/promotion-receipt.md)
after the patch-equivalent rebase, independent release checks and
green hosted CI.

2026-12-15. [S10 contextual void admission](slice10-typed-boundary-prerequisites/artifacts/release-void-promotion.md)
is published at release `c12e0da7` and Book `28d1e050`. TB-03 is done.
Generator and iterator design, wider S10 composition, and the S11 handoff
remain open.

2026-12-14. [S10's first two checkpoints](slice10-typed-boundary-prerequisites/artifacts/release-s10-promotion.md)
were independently revalidated with the current CLI changes and published
at `62120687`. [Delivery 02](slice10-typed-boundary-prerequisites/cc-prompt-iteration02.md)
continues TB-02 with formal-parameter lowering evidence.

2026-12-14. [S09 release promotion](slice09-public-resolved-owner-case-unit/artifacts/release-public-owner-case-promotion.md)
published the independently verified `7a5db687`.
[S10 opens](slice10-typed-boundary-prerequisites/slice-plan.md) on that
composition, starting with builtin guard parity and retaining nested
projection and effect behavior in its own assignment.

2026-12-14. [S09 closes](slice09-public-resolved-owner-case-unit/closing-report.md)
at independently verified `b6903e12` based on published release
`7fb021a3`. Public whole and fragment paths supply private owner and
case facts. The current flat output and guard behavior carry forward to
S10 typed boundaries and S11 qualified activation.

2026-12-14. [S08 promotion](slice08-native-resolved-owner-case-unit/artifacts/release-native-owner-case-promotion.md)
published the independently validated `1435a806` on
`release/0.6.x`. [S09 public resolved owner and case unit](slice09-public-resolved-owner-case-unit/slice-plan.md)
opens from that exact release under the existing Autonomous Mode. Its
first assignment retains flat public behavior and establishes unit-owned
case identities through an existing consumer.

2026-12-14. [S08 closes](slice08-native-resolved-owner-case-unit/closing-report.md)
at independently verified and published task source `1435a806`. Native
check, compilation, and declarations share an owned unit with typed local
identities and applicable lexical consumers. S09 receives this native
preparation and the alias-to-case and unit-isolation witness. S09–S13 remain
roadmap work, with QA-03 and original LC-02/05 retaining their broader gates.

2026-12-13. [S08's first native increment](slice08-native-resolved-owner-case-unit/cdc-verification.md)
is independently accepted at `d8e75d81`. NO-01/02 close for shared source
analysis and inline-exported type registration. The remaining native owner
and case identities, lexical queries and nested reconstruction are still S08.
QA-03 and original LC-02/05 retain their full criteria.

2026-12-13. The operator resumes Arc04 with [S08 native resolved owner and
case unit](slice08-native-resolved-owner-case-unit/slice-plan.md) after the
pushed BS-09 release merge `8a9a4e74`. S08 begins by joining the existing
native pre-emission semantic preparation and closing the inline-export
type registration gap. Typed owner and case queries, nested reconstruction
and qualified activation retain their recorded obligations.

Current2026-11-14: Arc05 S05 native generated-name source/delivery is
independently validated at82f1b65b; all8NH/BS-05 close with metadata PASS.
This supplies a native prerequisite only. Public/exact naming, qualified owner/
case/ABI and composition remain open; Arc04 implementation stays paused.
Retired S03 retains all15 dispositions/native759/public499 limits. Arc06 LI-04
receives exact c0ed→82 source/output/guide audit inputs; AWEX remains unopened
Arc02 maintenance. Release staysc60, with no ADT activation or next-slice action.

Current2026-11-14: [Arc05 S04](../arc05-binding-semantics-and-hygienic-emission/slice04-discard-aware-declarations/cdc-verification.md)
independently accepts discard-specific native declaration source/delivery
atc0ed4546, with all8DT/BS-04 closed after separate root closing-metadata PASS.
General naming, qualified
owner/case/ABI and composition remain open; Arc04 implementation stays paused.
Retired S03 keeps all15 original dispositions and native759/public499 limits.
Arc06 LI-04 owns broader API/declaration/guide/book accounting. Release staysc60;
this prerequisite does not activate qualified ADTs or open S05.

Current checkpoint2026-11-14: [release/0.6.x atc60](../arc05-binding-semantics-and-hygienic-emission/slice03-public-binding-discards/artifacts/release-integration-c60dea62.md#independent-release-verdict--accept--2026-11-14)
is independently integrated/validated. Operator-authorized Arc05 S04 opens
discard-aware native declarations on that task baseline. Arc04 local qualified
implementation stays paused; original retired-row/759/499 evidence is unchanged.
All later naming/owner/ABI/composition/library/book/human gates retain owners.
Older release0829/unopened-S04 notes below are historical.

Current checkpoint2026-11-14: [Arc05 S03](../arc05-binding-semantics-and-hygienic-emission/slice03-public-binding-discards/cdc-verification.md#final-correction03-verdict--accept--2026-11-14)
independently delivers remaining public/browser binding discards atc60dea62.
BS-01–03 are done; declaration/naming/composition and local qualified features
retain their owners and open gates. The retired S03 keeps all15 original row
dispositions and bounded native759/public499 evidence. Arc04 implementation
remains paused, S04 binding declarations unopened and release0829e892 unchanged.
Earlier status checkpoints below are historical.

Current checkpoint2026-11-14: [Arc05 S02](../arc05-binding-semantics-and-hygienic-emission/slice02-native-binding-discards/cdc-verification.md#final-correction04-verdict--accept--2026-11-14)
independently accepts remaining admitted native binding discards at9e6fb127.
Arc05 BS-01/02 are done; public parity, declarations, naming and local qualified
activation retain their existing owners and open gates. This is a task-branch
prerequisite only: release remains0829e892 and Arc05 S03 is unopened. Earlier
checkpoints below remain historical; Arc04 implementation remains paused.

Current checkpoint2026-11-13: the separately authorized
[Arc05 S01](../arc05-binding-semantics-and-hygienic-emission/slice01-public-source-discards/cdc-verification.md)
is independently accepted at49982409, closing public Source discards and R01.
Arc04 local ADT work stays paused; release remains0829e892. This changes only
the accepted prerequisite/status, not the roadmap or qualified-feature gates.
Earlier restructuring source pins and pause wording below are historical.

2026-11-13: the operator approves three distinct planning homes. Arc04 retains
its existing ADT identity, accepted design and S02 repairs, and records the
remaining local ADT feature roadmap below. General bindings move to
[Arc05](../arc05-binding-semantics-and-hygienic-emission/arc-plan.md); imported
modules, selective emission and library/API/docs handoff move to
[Arc06](../arc06-adt-modules-and-library-integration/arc-plan.md).

Arc04 implementation remains paused. A subsequent operator instruction resumes
only [Arc05 S01](../arc05-binding-semantics-and-hygienic-emission/slice01-public-source-discards/slice-plan.md)
for public discard completion and independent close. The following restructuring
checkpoint remains historical:
No slice is opened,22 is not resumed, and no source/build/probe/experiment or
release action follows. Task source remains clean at dba24d40 with public
discard R01 held; native759 is the latest accepted checkpoint and release is
0829e892. Prospective contributor settings remain Luna6 High CC / separate
Sol6.1 High CDC. Root owns design/planning Git/index and the paused source home.

Deliver local qualified construction, nominal values, matching and guards under
the [accepted S01 contract](slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md).
Type/case spelling is not owner identity. Preserve source qualifier reads/TDZ,
fresh per-unit metadata, token generativity, namespace/descriptor/mutability
contracts, exact arity, safe property keys and the no-mandatory-runtime policy.
No new language semantics, sidecar identity or optimizer winner is selected.

## Accepted inputs and remaining candidate slices

S01 design and S02 correctness remain accepted. S03 is retired, with eight
completed and seven open ledger rows after Arc05 S01 accepted B2-DISCARD-P.
Its original paths, partial B1 acceptance, failed and accepted candidates,
and unexecuted iteration 22 remain intact.
The [S03 carry-forward map](slice03-local-qualified-nominal-core/slice-plan.md)
assigns every unfinished criterion. Its accepted prerequisites are reusable
inputs, not newly fabricated historical slices.

S04–S07 keep their downstream identities and transfer as shown below.
The local core has completed its native S08 and public S09 preparation.
S10 has closed its bounded handoff. [S11 is scoped and preflighted](slice11-local-qualified-nominal-activation/slice-plan.md)
at the published compiler and Book pins. Its implementation entry gate
requires the real migration census, exact nominal and selected-value
witnesses, and the paired Book before default activation. S12 now
delivers the explicit export and real local consumer evidence.
S13 continues on the private branch with promotion held.

| Candidate | Useful result | Principal original obligations / dependencies |
| --- | --- | --- |
| [S08 native resolved owner/case unit](slice08-native-resolved-owner-case-unit/slice-plan.md) | Typed owner/case/query facts and scoped native consumers, including semantic check/compile/DTS pairing and nested reconstruction boundaries | LC-02/05; accepted B2-LX/B2-UNIT and settled identity contracts |
| [S09 public resolved owner/case unit](slice09-public-resolved-owner-case-unit/slice-plan.md) | Per-occurrence private requests and closed per-call owner/case facts through actual expansion and fragment/finalizer boundaries | LC-02/05, accepted B1/B2-LX, one existing macro expansion pass and per-call ownership |
| [S10 typed-boundary prerequisites](slice10-typed-boundary-prerequisites/slice-plan.md) | Builtin guard parity and nested annotation value, projection and effect handling required by the nominal feature | LC-04/05; known symbol, bigint, promise and nested-selector gaps require explicit dispositions. Existing simple-multi default/rest scope carries forward. |
| [S11 coherent local nominal activation](slice11-local-qualified-nominal-activation/slice-plan.md) | Qualified construction, nominal namespace/values, recursive qualified matching and required ADT guards agree across both compilers. Necessary corpus migration and paired Book land with it. | LC-02/03/04, S08/S09 facts, S10 prerequisites and relevant Arc05 native/public hygiene |
| [S12 declarations and local public consumers](slice12-public-adt-exports-and-declarations/slice-plan.md) | Exact JS/TS type/value ABI, CLI/browser-compile/embedded/JSON behavior and real declaration consumers describe the same local feature | LC-05/07; S11 and actual supported consumer policies |
| [S13 trusted initialization purity](slice13-trusted-initialization-purity/slice-plan.md) | Private typed provenance through owned initialization, serialization and code generation, including necessary feature-local support. Application effects remain visible. | LC-06/07, reviewed producer/writer contract and S11/S12 consumers |

Private semantic infrastructure may land before activation, without claiming
qualified runtime delivery. Activation must co-deliver a coherent minimum of
construction/matching/guards; static ownership cannot advertise qualified
semantics while emitting unrelated flat constructors. Feature migrations and
necessary immediate docs belong to their delivery slice, not deferred audits.

S08/S09 can be designed from accepted lexical/unit inputs without waiting for
every Arc05 row. S11 needs the specific accepted naming/discard semantics it
uses; numeric arc order is not dependency order. Full local-core composition,
independent review and retrospective remain arc-closing obligations.

## Preserved downstream identities and transfer

| Former roadmap slot | New concrete planning owner | Unchanged responsibility |
| --- | --- | --- |
| S04 imported interfaces and selective emission | Arc06 LI-01/S01 and LI-02/S02 | Actual module identity/ABI plus existing two-strategy experiment and frozen operator checkpoint |
| S05 build and research composition | Arc06 LI-03/S03 | Production selective/escaping outputs and repinned original JSON decoder |
| S06 API/documentation audit | Arc06 LI-04/S04 | Full affected-range/surface audit, coordinated with Arc01 whole-work audit |
| S07 conditional documentation implementation | Arc06 LI-05/S05 | Findings-driven guides/book edits or justified no-op, actual human acceptance |

Arc04 QA-04–06 remain open at their original paths and are fulfilled only by
their complete verifiers under these destinations. S03 LC-07/08 span actual
slice and arc composition; pointer changes do not close them. The
[Arc04 ledger](ledger.md) retains every original row/status.

## Limits and other owners

Reader RDEO/RDCL remain Project07 Arc03 A3-04. Existing I4/checked exits,
diagnostic warnings, tooling and same-version warm-cache limits keep their
owners. Public compile-to-ESM is distinct from existing browser run/load/eval;
the public API has no assertion-stripping option. S12 must specify actual
supported consumers and Arc06 LI-04 must account for policy impacts rather
than inventing successful routes. Original Project07 research, YAML/document,
library-source/licence and human-review obligations survive this compiler work.
The0.7.x AOT roadmap remains separate. No publication or release integration is
authorized by this restructure.

## Preserved v1 combined plan and status history

The following v1 text is retained as historical context, including its former
combined roadmap and dated ownership statements. Current execution authority,
scope and destinations are the v2.0 sections above; accepted S01 contracts and
original verification records remain normative. Issued prompts are unchanged.

2026-11-13 v1.27 current authority: implementation is OPERATOR-PAUSED for
accepted/failed/remaining reconciliation and discussion of a proper slice
split. Iteration22 was interrupted before source edits; task is clean at
dba24d40, release remains0829e892. Native759 acceptance and public R01 HOLD
are unchanged. No new source execution, slice or obligation transfer follows
this planning discussion until the revised approach is agreed. Original
records stay in place; S03 is not closed or retrospectively relabelled.

2026-11-13 v1.26 current review: independent Sol HOLDS public21 atdba24d40 on
R01, a lost preexisting nested catch-default validation walk. Actual valid raw
arrow runs0 and prints1; reserved eval compiles then fails ESM with SyntaxError.
Focused187 and bounded supplements pass, full/M6/citation/size intentionally
unrun. [S03 iteration22](slice03-local-qualified-nominal-core/cc-prompt-iteration22.md)
restores that traversal in exact3paths and preserves catch grammar isolation;
issued after separate source-readiness, source/build transferring on actual
dispatch. B2-DISCARD-P stays open, native
acceptance and all nominal/API/docs/book/human gates remain unchanged.

2026-11-13 v1.25 current handoff: public21 is CC proposed-done at clean
dba24d40/tree0ad99ea5, exact13 source/test paths. Its final corrected-tree
full gate, actual embedded62/14, citation and47747-byte gzip gates pass;
separate Sol software acceptance is pending. B2-DISCARD-P remains open.
Original authoring failures, the numeric-key emitter correction and exact
stalled-reader cleanup remain in the [S03 CC record](slice03-local-qualified-nominal-core/artifacts/increment-b2b3/public/cc/index.md).
The source-identified unmatched-close reader finding D-2611-RDCL joins existing
Project07 reader correction RDEO; it is not silently added to public21 or
accepted as repaired. Native discard acceptance and every broader S03 gate
remain unchanged. Root retains planning authority and owns source/build until
actual independent-review dispatch.

2026-11-11 current work: [S03 local qualified nominal core](slice03-local-qualified-nominal-core/slice-plan.md)
is open from independently integrated release `0829e892`. The finite protected-
host/reference prerequisite is independently accepted at 5caf3d87 (LC-01),
and per-call public type isolation at 3f197340 is accepted as partial LC-02.
The binding-role prerequisite IC-01 is independently accepted at e80f613b,
tree7376b33d after preserved iterations05–08 and both software HOLDs.
[Independent verification](slice03-local-qualified-nominal-core/artifacts/increment-ic01/correction02/cdc/README.md)
closes the bounded repair only. On2026-11-12 the operator authorizes B2's typed
owner/case and lexical design/implementation/review. Its
[architecture](slice03-local-qualified-nominal-core/artifacts/b2-owner-and-lexical-design.md)
uses occurrence-scoped typed identity and deferred private ADT resolution;
iteration09's B2a candidate bcb98482 is independently held on native dispatch,
public class defaults and named kernel-function scopes. Its correction804be5da
passes those focused controls but remains held on actual declaration visibility
across resolver/validation and wrappers. Correction595f672b passes R01–04 focused
controls but remains independently held on typed-header ordering and genfn
metadata/body alignment. Iteration12 candidate0e249caf passes exercised header/
D2 controls but remains held on native protected-host traversal of ignored
generator regions. Iteration13 is independently accepted at cleanf9be7cb8/
tree0ea27d21 for B2-LX only after complete native/public/delivery/full gates.
[Verification](slice03-local-qualified-nominal-core/artifacts/increment-b2a/correction04/cdc/README.md)
closes the lexical prerequisite, not B2b metadata transport or LC02–08. On2026-11-13
the operator resolves B2-ID-NAME: distinct source spellings identify distinct
bindings; emission must preserve them hygienically. B2b starts with the owned
native analysis-unit boundary, followed by identity/lookup/allocation and coherent
owner activation. The native owned-unit prerequisite B2-UNIT is independently
accepted at5554a4d6/treef632c415 after the strict Rustdoc-only correction of its
privacy oracle; all unchanged compiled-code evidence is explicitly retained.
Naming preparation also exposed ICU hoist/selector captures. Native B2-ICU-N
is independently accepted at228e8c99/tree5a2c9a4b: source/generated/shared-
generated/effects/canonical/cold/full gates pass; root verified its frozen
packet. Public B2-ICU-P is independently accepted at57c76c99/treef044d795,
including actual mapped cold55/14/browser/private integration proof, final
full gates and46857gzip. Ordinary source-binding hygiene and typed owner/case
activation remain open. Source-readiness now exposes a concrete underscore
contract gap, B2-ID-DISCARD: canonical scalar/array-parameter/array-catch probes
print7/99/7 and binder projectors disagree. On2026-11-13 the operator resolves
the question: `_` is discard in binding patterns, `_value` a normal binding.
Root's bounded native Surface value/guard/export/pattern checkpoint is
independently accepted759567f9/tree52dd6558 after preserved18–20: fresh
full/cold55/14/CLI/source/citation/size proof, frozen packet verified by root.
Only B2-DISCARD-N closes. Public/raw/catch/kernel discard
parity, DTS/docs and general naming/owner follow-through stay open. No broader
S03 acceptance is implied by this candidate.
Public21 is now issued after source-ready recipe review and two actual Lykn
baselines expose checked Bind block scope and nested-rest collection guards.
Its bounded public/private environment/guard/export/pattern counterpart uses
five canonical/embedded file pairs and real mapped browser/cold62/14 proof;
native acceptance is unchanged. Remaining raw/catch/owner/name and all S03 gates
retain their original scope.
B2-ID-NAME is already resolved; this new question does not reopen it.
No S03 completion follows from these prerequisites.
The eight-row plan retains local ownership, nominal runtime/guards, APIs/DTS,
private purity, migration and full consumer proof. S03 software is not yet
accepted. [S02 release integration](slice02-existing-adt-correctness/artifacts/release-integration-0829e892.md)
passes all three independent gates, including fresh release full checks and
cold installed-CLI/materialized-public proof. No remote/publication action ran.

Previous source gate: [S02 existing ADT correctness](slice02-existing-adt-correctness/cdc-verification.md#corrected-candidate-independent-source-and-runtime-verification--2026-11-11)
is independently closed at task `0829e892`, with all five PC rows and QA-02
done after final metadata review of planning b61c9968. The repair preserves flat constructors and
adds recursive match/conditional correctness, zero-field parity, necessary
sequence/hygiene dependencies and actual embedded delivery. Initial candidate
7b09a4e's embedded-payload hold and all evidence remain preserved. Release
was `685bbe1d` at that closure; the subsequent accepted integration is above.

[S01 design](slice01-contract-and-emission-design/cdc-verification.md#iteration04-final-design-acceptance--2026-11-11)
remains accepted at candidate 4d4aef29, verified in 30a7c78d against source
685bbe1d. S03 is now open on the repaired baseline. The seven-increment
decomposition remains unchanged.
S02's cold materialization proof does not establish same-version warm-cache
content invalidation. Existing Arc01 S04 I4/CV-03 retains checked early-return
work; S06/S07 still own the full API/docs/book/human obligations. No qualified
feature, emission experiment or production strategy is accepted by S02.

Deliver coherent type-qualified construction, matching and public JavaScript
access, grounded in the operator's 2026-11-10 approval. The agreed source
shape is a type declaring short variant names, with value use such as
Label:MissingField and (Label:Text "hello"), and match patterns such as
(Label:MissingField ...) and ((Label:Text text) ...). JavaScript consumers
receive the corresponding Label.Text access. The compiler resolves declared
constructor identity through bindings and imports, and distinguishes equal
case names belonging to different types.

Historical inspected baseline is 685bbe1dbbfdaf34ecf49017c22e43f7dc8adb95;
release/0.6.x now equals accepted S02 source 0829e892 after independent local
integration. S03 uses dedicated codex/qualified-adt-core from that exact state,
in the reused task worktree. Planning lives on its separate branch.
Design work consumes source read-only.
Implementation uses a dedicated non-default task branch when activated.
The established Luna 6 High CC and separate Sol 6.1 High review arrangement
continues. Each slice includes appropriate source, compiler and consumer
validation. Integration and publication retain their existing authority.

| Order | Usable increment | Required proof |
| --- | --- | --- |
| [S01 contract and emission design](slice01-contract-and-emission-design/slice-plan.md) | Reviewed source/runtime contract, affected-route map and a fixed emission-gate protocol | Resolve identity, scope, imports, guards, serialization, mutability and compatibility before dependent implementation. Prepare bounded native-esbuild comparison. |
| [S02 existing ADT correctness](slice02-existing-adt-correctness/slice-plan.md) | Correct nested constructor checks/bindings and zero-field declaration behavior in both compilers | Reproduce D-2611-NPAT and D-2611-ZVAR with original inputs and meaningful positive/negative regressions. |
| [S03 local qualified nominal core](slice03-local-qualified-nominal-core/slice-plan.md) | Execute qualified local construction and nested matching in native/public single-file output and the normal CLI | Fresh per-unit metadata, OwnerRef/CaseRef static universes, guarded/stripped behavior, declarations, diagnostics, initialization order and necessary migration. Review the finite host-dependency extension and private initialization-purity provenance before using them. |
| S04 imported interfaces and selective emission | Qualified imported owners/aliases resolve through actual module metadata and preserve identity | Implement the non-executing graph and real namespace/token/case ABI, then compare the two agreed same-module lowering strategies with 24 bundle cells per contributor. Operator agreement on the frozen checkpoint precedes execution; no winner is assumed. |
| S05 build and research composition | Accepted production lowering remains usable and selective in actual build/package consumers | Verify integrated selective/escaping namespace, public exports, declarations and final artifacts at their real source pins; re-pin/replay the JSON decoder with explicit representation changes. Prototype evidence alone cannot close this. |
| S06 public API and documentation audit | Identify every affected language, JS, Rust, CLI, generated and documentation surface | Trace actual changes and consumers, update obligations and coordinate the separate book. Feed the existing Arc01 whole-work audit. |
| S07 conditional documentation implementation | Implement findings from S06, or record a justified no-op | Verify actual guide/book/example corrections and retain operator source review. This remains the requested documentation placeholder. |

The source syntax is approved. S01 must settle its semantic and compatibility
details and testable emission design. A literal JavaScript object is one
possible layout. It cannot be selected on appearance alone. Preserve the
no-mandatory-runtime, no-new-Node/npm, optional packages, observable effects,
published API and micro-deployment requirements. Experimental results describe
their actual layout and tool pins, with no extrapolated tree-shaking claim.

Version 1.1 supersedes the six-increment v1.0 sequencing: S03 was qualified
construction including imports and the preliminary comparison; S04 was final
build/research composition; S05/S06 were audit and conditional documentation.
S01 exposed enough distinct interface/host/initialization work to split the
qualified core from imported resolution and comparative lowering. Existing
criteria and documentation duties are retained, with later increments shifted.
This is an in-scope decomposition under the operator's S01 Autonomous Mode
request, not authority for source integration, publication or extra experiments.

S03 establishes the common nominal frontend and single-file semantics without
selecting a winning builder strategy. S04 then starts from that accepted core,
adds imported metadata/ABI support and the two candidate lowering paths, and
freezes candidate pins, fixtures, commands and oracles before the agreed gate.
Both strategies keep token/cases/facade in the declaring module and the same
export ABI; L1 accesses facade members and L2 links statically resolved case
bindings/imports while preserving the actual qualifier read. Independently
cached identity/case sidecars were rejected during S01 design because they
can violate generativity. No user namespace-import syntax is introduced.

S02's existing-ADT repair can proceed independently of the emission choice
after its source-ready assignment. S05 checks the final implemented
build/package consumers against the semantic and size oracles. Prototype and
integrated production evidence have their own pins, populations and verdicts.
The runtime/type-guard host dependencies and current backend keyword
differences must be inspected honestly, not hidden by the new representation.

This arc owns D-2611-NPAT/ZVAR source corrections and the qualified-constructor
design. It takes the adjacent NE-T02 guard-contract question as an explicit
design input. D-2611-RDEO remains a separate reader correction under Project07
Arc03. RTCK and existing guide/book findings keep their owners, coordinated
with S05/S06. The compiler's internal AST redesign is a separate decision.
Project07's original research evidence, final synthesis and library handoffs
survive this detour, including every YAML and human-review obligation.

## Version history

- 2026-12-19 v2.24. Record the composed native S13 checkpoint and its
  remaining compatibility and publication decisions.

- 2026-12-19 v2.23. Reconcile the published S12 close and active private
  S13 checkpoint with Project11's planned parametric work.

- 2026-12-17 v2.22. Record the published S12 compiler and Book,
  closure of its five rows, and the remaining S11, S13 and Arc06 scope.

- 2026-12-17 v2.18. Scope S11's coherent local feature and pair it
  with a release preflight, explicit migration gates and Book delivery.
- 2026-12-17 v2.17. Record the published D28 compiler and Book pair
  for S10's verified handoff to S11.
- 2026-12-17 v2.16. Record S10's independently verified bounded handoff,
  the local compiler and Book candidates, and Arc04 ownership of the
  deferred geometries.
- 2026-12-15 v2.15. Record verified publication of the S10 void compiler
  increment and its paired Book pages.

- 2026-12-15 v2.14. Record local S10 void and paired Book acceptance while
  retaining the generator, iterator and wider nominal prerequisites.

- 2026-12-14 v2.13. Record the first two S10 release checkpoints and
  continue TB-02 with formal-parameter evidence.
- 2026-12-14 v2.12. Record S09 release promotion and open S10 with the
  first bounded builtin guard parity assignment.

- 2026-12-14 v2.11. Close public S09 and carry its exact source and
  consumer verification to the S10–S13 roadmap and Arc06 audit.

- 2026-12-14 v2.10. Record the native S08 release promotion and open S09
  public owner and case preparation from the published release.

- 2026-12-14 v2.9. Close the five native S08 criteria and pass the scoped
  native evidence to the existing S09–S13 and Arc06 owners.

- 2026-12-13 v2.8. Accept S08 NO-01/02 and carry the exact native CLI/analysis
  range to Arc06. Preserve the remaining owner/case and qualified activation
  gates.

- 2026-12-13 v2.7. Resume local ADT work by opening S08 on the pushed
  binding release with an initial native semantic preparation increment.

- 2026-11-14 v2.6: Carry Arc05 S05's independently validated native generated-
  name source/delivery at82 into the paused prerequisite map, with final root
  metadata PASS. No original row/759/499 bound or qualified activation changes.

- 2026-11-14 v2.5: Carry independently accepted Arc05 S04 declaration source/
  delivery atc0ed into the existing prerequisite map, preserving retired rows,
  paused qualified activation and later API/composition owners; separate
  DT-08 closing-metadata PASS confirms full BS-04 close.

- 2026-11-14 v2.4: Record independently integratedc60 and Arc05 S04 opening;
  no qualified-feature activation or retired-row status change.

- 2026-11-14 v2.3: Record accepted Arc05 S03 public/browser binding prerequisite
  c60dea62 without broadening retired-row evidence or activating qualified ADTs.

- 2026-11-14 v2.2: Record independently accepted Arc05 S02 native-binding
  prerequisite9e6fb127; no structural roadmap or qualified-feature change.

- 2026-11-13 v2.1: Arc05 S01 supplies accepted public Source discards49982409;
  record the resolved R01 prerequisite without activating local qualified ADTs.

- 2026-11-13 v2.0: Operator-approved three-arc decomposition. Retain Arc04 for
  local ADT feature candidates S08–S13; record general binding owner Arc05 and
  downstream S04–S07 transfer to Arc06. Retire S03 only as an execution
  container; preserve every criterion, verdict, path and implementation pause.

- 2026-11-13 v1.27: Record operator implementation pause before22 source edits;
  reconcile live Git/acceptance and discuss new boundaries before replanning.

- 2026-11-13 v1.26: Record independent R01 HOLD on catch-default traversal and
  source-ready issued22 correction, preserving all original evidence/parent gates.

- 2026-11-13 v1.25: Record public21 proposed-donedba24d40 and final corrected
  gate evidence, exact reader-process cleanup and routed reader finding.
  Preserve independent software acceptance and all parent obligations.

- 2026-11-13 v1.17. Accept B2-UNIT only at5554a4d6 after corrected privacy proof,
  new Rustdoc/provenance and qualified retention of independent compiled-code
  gates. Naming hygiene/owner activation/LC02–08 and full S03 remain open.

- 2026-11-13 v1.16. Preserve B2b1 candidatecf432622 and its green independent
  runtime/full gates, with bounded privacy-test HOLD and source-ready correction.
  No owner/name feature or B2-UNIT acceptance is inferred.

- 2026-11-13 v1.15. Record explicit source-name identity decision and prepare the
  first owned native analysis-unit boundary for B2b. No naming/owner behavior
  or broader S03 acceptance follows from the decision alone.

- 2026-11-13 v1.14. Independently accept bounded B2-LX atf9be7cb8, with complete
  final-source/full/cold/runtime/private proof. Preserve original/final packets,
  all earlier HOLDs, unanswered B2-ID-NAME and the complete remaining S03 scope.

- 2026-11-13 v1.13. Record clean correction04 candidatef9be7cb8 and independent
  review transfer, with CC full-check snapshot separated from the final public
  test-only delta. All original lexical/nominal/API/book/human gates survive.

- 2026-11-13 v1.12. Preserve correction03 independent R05 HOLD and author bounded
  correction04 for the remaining native source host-policy client. Actual public
  compile is green; no unsupported raw-source validator API is introduced.

- 2026-11-13 v1.11. Preserve R05 HOLD with supported header macro witnesses and
  native/public inert-metadata controls; issue correction03 after pure-parser
  and genfn slot source-readiness. All original scope/gates and name policy stay.

- 2026-11-13 v1.10. Preserve corrected B2a's R04 HOLD and issue correction02's
  shared enclosing-declaration query after actual default/wrapper/source review.
  Retain earlier focused successes, all gates and pending operator name policy.

- 2026-11-12 v1.9. Preserve B2a independent HOLD and issue consolidated first
  correction after separate source-readiness review. Retain B2-ID-NAME and all
  original scope; no release or nominal acceptance.

- 2026-11-12 v1.8. Issue B2a lexical checkpoint after explicit B2 authorization
  and source-readiness review. Retain typed metadata, nominal runtime, purity
  and all original LC obligations; no release/experiment authority.

- 2026-11-11 v1.7. Accept S03's bounded IC-01 binding-role repair at e80f613b
  after independent actual source/runtime/full/delivery verification. Resume B2
  preparation; retain LC-02–08, native ordering/class/clause and API obligations,
  historical failures and unchanged release0829.

- 2026-11-11 v1.6. Settle the IC-01 binding-role recipe after source-readiness
  corrections and issue iteration05 under explicit operator authority. Preserve
  source Func/class scope carryovers for B2 and all original nominal/API gates.

- 2026-11-11 v1.5. Record accepted S03 host foundation and per-call metadata
  isolation with their exact pins. Keep LC-02–08 open and prepare the observed
  emitted-binding prerequisite; no new release integration or nominal claim.

- 2026-11-11 v1.4. Independently integrate S02 to local release 0829e892 and
  open S03 with preserved eight-row delivery and bounded host foundation first.
  Record browser compile/eval and initialization-support proof distinctions;
  imported/emission/operator, composition and API/docs/human gates survive.

- 2026-11-11 v1.3. Record S02 source and documentary acceptance at task 0829e892,
  actual embedded delivery and explicit existing limits.
  Release stays 685bbe1d and the seven-increment scope/gates are retained.

- 2026-11-11 v1.2. Record S01's independent design acceptance, source-unchanged
  boundary and next S02 handoff. No change to the v1.1 scope, sequencing,
  criteria, source gates or operator experiment/human-review duties.
- 2026-11-10 v1.1. S01's design/review exposed separate local semantics,
  imported-interface/ABI and emission-proof prerequisites. Split former S03,
  move comparison to new S04 and composition to S05, and retain the audit and
  conditional documentation as S06/S07. Reject cached identity sidecars;
  preserve single-module generativity and actual qualifier initialization.
  No acceptance criterion, original evidence or operator execution gate is
  removed. The source remains unchanged during S01.
- 2026-11-10 v1.0. Opened from the operator's approval of qualified constructor
  and pattern syntax, static resolution, distinct owner identity and emission
  validation. The JSON trial supplied independently reproduced ADT defects.
