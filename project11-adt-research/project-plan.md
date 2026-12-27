---
project: project11-adt-research
status: active
version: "1.64"
planned-release: null
related: [project03-language-evolution, project07-core-library-research, project08-maintenance, project09-htmx-port, project15-named-options-and-filesystem, project21-functional-composition]
---

# Lykn ADT research

## Current assignment

2026-12-27. [Duncan closed the comparison](../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/source-review.md)
and dropped `and-then-with`. Keep stage-local conversion and two-argument
sequencing. Arc06 still owns package and propagation decisions.

2026-12-23. Pause this Arc06 design thread for [Project21](../project21-functional-composition/project-plan.md).
Hold `and-then-with`. Return with a working comparison of closures,
composition and existing sequencing before expanding the API. Preserve
S01, the accepted design choices and unresolved AD-09 obligations.
This does not change the status of concurrent compiler work.

2026-12-23. [Arc06 S01 engineering review](arc06-option-result-and-propagation/slice01-local-result-design/cdc-verification.md)
is complete. [The API and propagation decisions](arc06-option-result-and-propagation/slice01-local-result-design/artifacts/contract.md)
remain with Duncan. Project03 receives the lexical return and prelude
evidence. Keep AD-09 open and implementation held.

2026-12-23. [Arc05 integrated](arc05-parametric-callables-and-modules/promotion.md)
on compiler `c69dbae3` and Book `34fc767`. Both GitHub runs passed.
[Arc06 S01](arc06-option-result-and-propagation/slice01-local-result-design/slice-plan.md)
is a private design trial. Hold dependent implementation for review.

2026-12-23. [Arc05](arc05-parametric-callables-and-modules/closing-report.md) closed privately at
compiler `c69dbae3` and Book `34fc767`. All seven criteria and AD-08
passed. The earlier promoted pair still lacks the open generic fallback
correction. Integrate that pair of corrections before the next release.
[Arc06](arc06-option-result-and-propagation/arc-plan.md) owns the
optional Result API and propagation design. AD-09 remains open.

2026-12-23. [C2](../project03-language-evolution/arc16-local-parametric-callables/artifacts/c2-promotion.md)
passed both hosted gates. [M1 design](../project03-language-evolution/arc17-parametric-module-interfaces/slice01-interface-contract-and-entry/closing-report.md)
passed. [LI-01](../project03-language-evolution/arc06-adt-modules-and-library-integration/slice01-imported-adt-interfaces/ledger.md)
and M1 S02 [passed hosted checks](../project03-language-evolution/arc17-parametric-module-interfaces/artifacts/reader-promotion.md).
[S03 producer verification](../project03-language-evolution/arc17-parametric-module-interfaces/slice03-producer-verification/closing-report.md) [passed CI](../project03-language-evolution/arc17-parametric-module-interfaces/producer-promotion.md) at `86eccc36`. [S04](../project03-language-evolution/arc17-parametric-module-interfaces/slice04-imported-consumers/closing-report.md) [passed hosted checks](../project03-language-evolution/arc17-parametric-module-interfaces/consumer-promotion.md) on compiler `c73f176c` and Book `e95e09c`. AD-08 stays open.
[M2](../project03-language-evolution/arc18-imported-helper-evidence/promotion.md) passed CI at compiler `6f2774dd` and Book `d305b49`. [M3](../project03-language-evolution/arc19-module-compatibility/closing-report.md) passed privately for one rebuilt 0.6 graph. [Both M3 hosted checks passed](../project03-language-evolution/arc19-module-compatibility/promotion.md). [Immutable default activation](../project03-language-evolution/arc20-immutable-adt-default/promotion.md) passed hosted checks at compiler `438fdc2a` and Book `d805d824` after all seven packages were rebuilt.

2026-12-22. [Local higher-order calls](arc05-parametric-callables-and-modules/ledger.md)
passed privately. AD-08 remains open for module evidence and composition.

2026-12-22. [C1 promoted](../project03-language-evolution/arc16-local-parametric-callables/artifacts/promotion-receipt.md). Arc05 S02 receives C2 under AD-08.

2026-12-22. [Arc05 S01](arc05-parametric-callables-and-modules/arc-plan.md)
accepts the private Project03 C1 pair `4c124abf` and Book `9472482`.
AD-08 remains open for C2 and module work. Propagation comes later.

2026-12-22. [Arc04 accepted privately](arc04-local-parametric-adts/closing-report.md)
after correcting unused generic cases in `7afe1df8`, paired with
Book `9c769baf`. The release pin still needs this correction.

2026-12-21. [Project03 promoted the L1/L2 pair](../project03-language-evolution/arc13-local-parametric-construction/artifacts/promotion-receipt.md)
for PA-01, PA-02, and PA-05. The compiler and Book cover lexical declarations, local
construction, typed binds, branch joins, and direct local callable contexts.
Applied matching retains its own acceptance gate.

2026-12-21. [Arc04 PA-01](arc04-local-parametric-adts/ledger.md)
receives [L1 declaration evidence](../project03-language-evolution/arc12-lexical-type-parameters/closing-report.md)
on the private compiler and paired Book.

2026-12-20. [Option A and typed bind](arc03-parametric-type-contract/slice02-type-constructors-and-parameters/artifacts/syntax-decision.md),
[the S03 callable design](arc03-parametric-type-contract/slice03-callable-relationships-and-gradual-boundaries/artifacts/callable-decision.md)
and [S03a](arc03-parametric-type-contract/slice03a-immutable-adt-defaults/artifacts/representation-decision.md)
are accepted. [S04](arc03-parametric-type-contract/slice04-integration-and-staged-delivery/closing-report.md)
is accepted. [L0a and L0b](../project03-language-evolution/arc11-annotation-and-function-head-diagnostics/closing-report.md)
[shipped on 2026-12-21](../project03-language-evolution/arc11-annotation-and-function-head-diagnostics/artifacts/promotion-receipt.md).
The [private Chapter 10 draft](arc03-parametric-type-contract/slice04-integration-and-staged-delivery/artifacts/book-receipt.md)
preserves the worked examples. Keep [callable effects and higher ranks](artifacts/callback-effects.md)
separate. [`:where`, constraints and capability requirements](artifacts/where-constraints.md)
remain discoverable as D-2612-WHER, outside the first delivery.

2026-12-20. [Project03 Arc10](../project03-language-evolution/arc10-adt-subject-evidence/closing-report.md)
delivers the local family proof on release compiler `c2fdff16` and
Book `262e1d3e`. Use the [implementation sequence](artifacts/implementation-sequence.md)
to carry its examples into PT-04/07, PA-03/06 and PG-03/07. Keep the
original release baseline for comparisons.

2026-12-19. [Arc03 S01](arc03-parametric-type-contract/slice01-current-types-and-consumer-witnesses/closing-report.md)
closes the baseline audit on release 746202ca and Book 33abd069. The next
discussion concerns type constructors, parameter identity and substitution.
Generics implementation remains unopened.

## Parametric types and Result propagation roadmap — 2026-12-19

**Approved planning direction.** Start with explicitly declared rank-1
parameters and contextual inference. Check definitions for every admitted
type and reject unresolved arguments. Keep mutable containers invariant,
ordinary JS erased and nominal identity per evaluated producer. Preserve
the distinction between an owner's identity and evidence for a payload
after mutation. The [contract witnesses](arc03-parametric-type-contract/arc-plan.md#first-contract-to-evaluate)
are the design baseline. Syntax and receiving compiler assignments await
the design review.

Decide versioned type metadata separately from the runtime ABI and require
trusted helper-return evidence before closing an imported subject. Use
explicit error conversion and lexical propagation with a real optional
package. Retire the historical implicit constructor assumption under
[RP-07](arc06-option-result-and-propagation/ledger.md) and use the
[file application](arc06-option-result-and-propagation/arc-plan.md#reference-application)
for the progressive Book lesson. The [current sequence](artifacts/implementation-sequence.md#current-opening-order)
replaces the earlier opening advice. The existing definitions of done,
independent checks and paired Book requirement apply to all 17 candidates.

Duncan requests a concrete parametric-type roadmap after the Project07
filesystem and JSON error-handling discussion. The historical DD-17/DD-21
deferrals and existing Option/Result proposal identify the need without an
active implementation assignment. Four planned delivery arcs now carry
the type-system contract, local parametric ADTs, generic callable/module
relationships and optional Option/Result plus structured propagation.
The concrete local `try!` investigation can proceed independently of
general parametric support when separately opened. Project03 retains the
compiler and module engineering ownership. Project07 retains the JSON/YAML
research and production library scope. All existing ADT evidence and
acceptance rows survive. These arcs are planned, with no release selected.

## Explicit-any native component promoted — 2026-12-15

The [Project 03 Slice 26 promotion receipt](../project03-language-evolution/arc01-compiler-semantic-integrity/slice26-explicit-any-match-fallback-census/artifacts/promotion-receipt.md)
records release compiler `425d4c2d` and Book `72fd7b4b` for the direct
`:any` fallback rule.

## Explicit-any native component accepted locally

[S26 close](../project03-language-evolution/arc01-compiler-semantic-integrity/slice26-explicit-any-match-fallback-census/closing-report.md)
accepts the narrow fallback rule, all 25 measured migrations and six Book
sections at source `425d4c2d` and Book `72fd7b4b`. All eight production criteria pass
independent review. Some runtime availability remains separately tracked and
Point's existing example failure remains visible. The broader open-value,
public, library, ABI, research and human gates stay open. No promotion occurred.

## Explicit-any native component authorized — 2026-12-15

Operator reviewed S26's25projected migrations and opens
[production iteration01](../project03-language-evolution/arc01-compiler-semantic-integrity/slice26-explicit-any-match-fallback-census/cc-prompt-iteration01.md)
for plain direct resolved:any source fallbacks and6paired Book files through
independent local close. Eight PE rows are open. Some runtime constructors are
separately tracked; broader agreement/research/public/library/ABI/human gates
remain open. No promotion/publication or next implementation is authorized.

## Explicit-any census ready for review — 2026-12-15

[Project03 S26 checkpoint](../project03-language-evolution/arc01-compiler-semantic-integrity/slice26-explicit-any-match-fallback-census/artifacts/checkpoint-report.md)
independently reconciles25projected missing-fallback sites in20baseline-valid
compiler inputs across13files. All five census criteria are verified; source
policy and Book remain unchanged. Four affected Book caller pages exceed the
future10§5/§7 pair, so migration behavior and ownership need Operator review
before enforcement. The broader open-value agreement, research synthesis,
public/library/ABI and human gates remain open.

## Explicit-any fallback census authorized — 2026-12-15

[Project03 S26](../project03-language-evolution/arc01-compiler-semantic-integrity/slice26-explicit-any-match-fallback-census/slice-plan.md)
is planning/migration census only for direct lexically resolved:any formals.
Actual native/source/fence populations and baseline-valid migration candidates
will support Operator review. Future paired Book10§5/§7 remains a proposal;
Book2c90 is not edited. This neither activates the open-fallback agreement nor
expands it to aliases/all-unproved/public/library/ABI. Enforcement stays held.

## Native closed-family component promoted — 2026-12-15

The [Project03 S25 promotion receipt](../project03-language-evolution/arc01-compiler-semantic-integrity/slice25-native-closed-match-coverage/artifacts/promotion-receipt.md)
records release compiler `57182213` and Book `2c90f1a8` for the initial
closed-family proof and coverage component.

## Native closed-family component accepted locally — 2026-12-14

[Project03 S25 close](../project03-language-evolution/arc01-compiler-semantic-integrity/slice25-native-closed-match-coverage/closing-report.md)
accepts all eight NC rows at source b58e10eb/Book2c90f1a8, after ordered Gate A
proof/migration acceptance at ad8281de and Gate B enforcement. The reviewed
fresh local fielded-subject envelope now receives full-family coverage across
retained native positions, with compatible legacy behavior and paired six-file
Book delivery. Both contributors' real make checks, actual warm consumer routes,
native positive/negative outputs, HTML/EPUB and AI in-app reading passed.

This completes that bounded local component, not the broader exhaustiveness
contract or this research project. Open values, broader provenance/aliases/
guards/zero-field subjects, public/browser/staged analysis, Boolean/payload,
qualified/imported/library/ABI decisions, audit synthesis and human/edition
acceptance remain open. Source and Book candidates are unpublished; promotion
and further implementation require their own authority.

## S25 proof gate accepted; paired delivery proceeds — 2026-12-14

[Project03 S25 Gate A decision](../project03-language-evolution/arc01-compiler-semantic-integrity/slice25-native-closed-match-coverage/artifacts/gate-a-cdc-review.md)
accepts clean ad8281de, with final native/extraction replay and0 projected
caller migrations under the narrow fresh local proof. Book6461a26 is unchanged.
[Gate B](../project03-language-evolution/arc01-compiler-semantic-integrity/slice25-native-closed-match-coverage/cc-prompt-iteration01.md)
now delivers native enforcement and six Book files before independent full
source/runtime/route/reader verification. Eight NC rows remain open. This does
not complete broader provenance/open/public/library/ABI or human/edition gates,
nor authorize promotion/push. The initial issued prompt remains historical.

## S25 ordered compiler/Book delivery opened — 2026-12-14

[Project03 Arc01 S25](../project03-language-evolution/arc01-compiler-semantic-integrity/slice25-native-closed-match-coverage/slice-plan.md)
starts dormant private proof and actual native migration preflight at e4d431b7,
with Book6461a26 held read-only until independent Gate A acceptance. Gate B then
delivers native diagnostics and the six-file lesson under the same selected
contributors. Eight NC rows open; broader provenance/open/public/nominal/ABI/
library and human/edition gates retain their owners. No promotion or push.

## Native closed-subject implementation scoped — 2026-12-14

[Project03 Arc01 S25](../project03-language-evolution/arc01-compiler-semantic-integrity/slice25-native-closed-match-coverage/slice-plan.md)
scopes the native closed-ADT positions portion of the approved contract, with
paired Book chapters10/33 and eight open NC rows. Read-only real baseline and
source inventory show that pattern/declaration facts do not establish subject
membership. One delivery first proves a narrow local producer/discriminant/
effects envelope and inventories migration, then enables native diagnostics.
Guard/structural warning S23/S24 are now promoted (current source d5dba507,
Book6461a26). Legacy unproved top-level diagnostics remain compatible. Open-value
fallback enforcement, broader provenance/public/staged/browser parity, Boolean/
payload domains, nominal/ABI/imported/library and human/edition acceptance stay
with their existing gates. No mutation prompt or implementation is opened.

## Structural warning pair delivered locally — 2026-12-14

[Project03 Arc01 S24](../project03-language-evolution/arc01-compiler-semantic-integrity/slice24-structural-match-usefulness/cdc-verification.md)
independently closes source4725ad2 and Book6461a26 chapter10 §5, all five SU
rows. Guard and structural native warning components now have paired lessons;
S23 is promoted, S24 remains a clean local candidate pending promotion authority.
Opaque prior-row coverage is conservative, with structural-only acceptance and
runtime unchanged. Uniform/open-fallback enforcement, public/traversal/ABI,
caller migration, Option/Result/library decisions and edition/human acceptance
remain held/open. This updates the existing handoff, not the research project's
definition of done or a new implementation opening.

## Structural warning implementation opened — 2026-12-14

Operator opens [Project03 Arc01 S24](../project03-language-evolution/arc01-compiler-semantic-integrity/slice24-structural-match-usefulness/slice-plan.md)
through local independent verification/closure at source7a5db687/Book26267637,
with the same selected models. The warning-only and truthful §5 lesson
boundaries remain unchanged; uniform enforcement, public/traversal/ABI,
libraries and promotion retain their existing gates.

## Structural warning follow-up scoped — 2026-12-14

[Project03 Arc01 S24](../project03-language-evolution/arc01-compiler-semantic-integrity/slice24-structural-match-usefulness/slice-plan.md)
plans the remaining structural-warning component and Book chapter10 §5.
Promoted source115eb9a4 and Book26267637 are the checked baseline. The scope
separates opaque prior-row reachability from future explicit open-fallback
enforcement, with actual matching/missing-key/null, genuine redundancy and
nested mixed-field controls. Implementation is unstarted; no new publication.
Uniform/public/traversal/ABI and library decisions retain their existing gates.

## Guard component delivered by Project03 — 2026-12-14

[Project03 Arc01 S23](../project03-language-evolution/arc01-compiler-semantic-integrity/slice23-guard-aware-match-usefulness/cdc-verification.md)
is independently closed at task source115eb9a4 and paired Book28643306. Only
guarded prior-row native usefulness and chapter10 §4 are delivered. Structural
warning/open-fallback work, uniform enforcement, public parity and all library
candidates remain held. Source/Book promotion, broader research synthesis and
human/edition gates remain pending; no next implementation is opened here.

Establish what Lykn's algebraic data types guarantee today, which guarantees
developers need at module and JavaScript boundaries, and which common operations
would earn an optional standard-library home. Keep the evidence useful even if
implementation is deferred.

## Definition of done

A pinned, reproducible capability matrix reconciles the guides, Lykn Book,
compiler routes and delivered packages. Every relevant deferral has an owner
or an explicit unassigned status. A decision record identifies which contract
changes, documentation fixes and library experiments are worth pursuing, with
evidence, dependencies, compatibility costs and independently reviewable
acceptance criteria. This is the original research definition of done.

The 2026-12-19 roadmap amendment adds four delivery arcs. For the extended
project to close, require an accepted parametric type contract, independently
verified local parametric ADTs, generic callable and module composition, and
the agreed optional Option/Result API and structured propagation exercised
by a representative filesystem/decoder consumer. Receiving source scopes
may deliver in Project03 or separately assigned optional package work;
their exact implementation and independent integration evidence must
compose into the new Project11 rows. The operator may later explicitly
revise delivery scope through the plan-change process. The original
research, coverage, owner, documentation and human gates still apply.

Existing engineering ownership stays with Project03
[Arc04](../project03-language-evolution/arc04-qualified-adts/arc-plan.md)
for local qualified and nominal ADTs, [Arc05](../project03-language-evolution/arc05-binding-semantics-and-hygienic-emission/arc-plan.md)
for shared binding and emission prerequisites, and
[Arc06](../project03-language-evolution/arc06-adt-modules-and-library-integration/arc-plan.md)
for imported identity, selective delivery and integration. Project07 retains
its JSON/YAML research and library deliverables. Project08 owns the bounded
issue #9 regression. Project09 owns htmx's application and delivery checks.

## Roadmap

| Arc | Usable result | Delivery home and inputs | Status |
| --- | --- | --- | --- |
| [01 ADT capability audit](arc01-adt-capability-audit/arc-plan.md) | A release-pinned guide/Book/support matrix, deferral inventory, comparison and concrete reproducers | This arc's evidence, beginning with current 0.6.x and the Book's main branch. Prior Project03, 07, 08 and 09 reports provide their stated scope. | Focused Slice02 exhaustiveness audit independently reproduced and locally closed; Operator review, broader census and synthesis remain open. |
| 02 Contract and library decisions | Establish subject evidence and uniform coverage, then decide the minimum optional Option/Result surface | [Exhaustiveness contract](artifacts/exhaustiveness-contract.md) and [Option/Result design proposal](artifacts/option-result-api-proposal.md). Library work needs accepted consumer evidence. | Contract recorded; Project03 S25's narrow native component and paired Book are accepted locally at b58e10eb/2c90f1a8. Broader coverage/provenance and draft library API remain open. |
| [03 Parametric type contract](arc03-parametric-type-contract/arc-plan.md) | Settle type parameters, type constructors, substitution, callable relationships, inference and gradual/runtime/module boundaries | DD-17/DD-21 deferrals, Arc01 evidence, Arc02 use cases, accepted Project03 local ADT and interface contracts | [Design accepted](arc03-parametric-type-contract/closing-report.md). |
| [04 Local parametric ADTs](arc04-local-parametric-adts/arc-plan.md) | Deliver typed local declarations, concrete instantiation, constructor and match behavior | Arc03 contract and specific accepted Project03 ADT prerequisites; receiving compiler implementation | [Accepted privately](arc04-local-parametric-adts/closing-report.md) |
| [05 Parametric callables and modules](arc05-parametric-callables-and-modules/arc-plan.md) | Deliver generic functions, typed callbacks and imported generic type/interface relationships | Arcs03–04, accepted Project03 Arc06 imported interfaces and delivery | C1 promoted, C2 accepted privately. Modules open |
| [06 Option, Result and structured propagation](arc06-option-result-and-propagation/arc-plan.md) | Prove concrete local propagation, then deliver the accepted shared typed Result/Option and imported propagation pipeline | Arc02 API design; local proof can proceed beside Arcs03–05. Shared typed delivery consumes Arcs04–05 and actual package/Project07 consumer evidence | Planned |

The [cross-project implementation sequence](artifacts/implementation-sequence.md)
maps accepted Project03 task deliveries, remaining proposed parallel work and
paired Book deliverables; proposed future work remains a plan, not authority.

On 2026-12-14 the Operator opened the guard-warning component only as
[Project03 Arc01 S23](../project03-language-evolution/arc01-compiler-semantic-integrity/slice23-guard-aware-match-usefulness/slice-plan.md),
with chapter10 §4 in a paired dedicated Book branch. Native release preflight
at `7fb021a3` reproduced the false guarded fallback warning; structural warning
and coverage candidates remain held. Library implementation remains unopened.

## Lykn Book delivery

Every future implementation plan arising from Project11 includes a Lykn Book
deliverable in the owning slice. Before the slice opens, name the Book files,
the lesson each change affects, the author and reviewer, and the language and
Book revisions the examples will target. Where another project owns
implementation, carry that deliverable into its plan and retain a link here.
Book content lives in the separate Lykn Book repository. Its
[edition plan](../project02-language-toolchain-alignment/arc16-book-0.6.0-edition/arc-plan.md)
retains edition-wide acceptance.

- **Teach from a concrete example.** Show what the reader is trying to express,
  walk through a small complete program, then explain the guarantee, its
  consequences and how to diagnose or migrate a failing case. Keep internals
  in the compiler chapters and link to them when they help the reader.
  Preserve the Book's voice and chapter flow.
- **Pair the Book with the change.** Cover the contract introduced or corrected
  in the same delivery slice. Include success, expected rejection or fallback,
  and migration examples where they illuminate different decisions. Keep
  proposed features out of examples that teach a released version.
- **Verify both behavior and readability.** Run changed executable fences
  through the Book's release-appropriate `lykn test --docs` route. Check
  negative diagnostics and significant output against the pinned compiler
  routes and package bytes used in the examples. Record the language and
  Book revisions, outputs, and skipped fences. Read the rendered passages in
  context and check navigation links, pacing and whether the examples explain
  the trade-offs a reader will encounter.
- **Track paired acceptance.** Record the Book revision and review evidence
  beside the source acceptance. If source and Book land at different times,
  keep the Book criterion visibly open until the paired revision is reviewed.

Starting points in Book main at `c76ab710` are Chapter 10 §§2–7 and
Chapter 33 §§4–6 for ADT semantics and compiler diagnostics, Chapter 10 §8
and Chapter 13 §§4–6 for Option/Result and composition, and Chapter 14 for
JavaScript boundaries. Chapter 16 is the starting point for module
imports and consumption. Recheck these locations when planning each slice.
For Option/Result, use a worked input or decoder example that shows missing
data, explicit null and an expected failure. Show explicit imports when the
real package is available. For exhaustiveness, pair a closed ADT example
with an open object example so readers can see when they own the fallback.

## Execution and authority

The initial 2026-12-14 request covered diagnosis, comparison and this planning
home. Its coordinator-authored current-support audit and direct local probes
retain their original evidence strength; independent verification of that full
initial scope remains open.

The 2026-12-14 follow-up authorizes Autonomous Mode for Arc01 Slice02's focused
exhaustiveness audit, with Sol 6.1/high coordination and separate Luna 6/high
execution and independent review contexts. The recorded task source is pinned
at `904b13a5a8564793f2c248461407a534db5e0a64`; local planning commits are authorized.
The endpoint is independently reviewed findings and local planning close, then
Operator review before any compiler fixes. Broader membership, nominality,
imports/declarations, Slice03 and Arc02 are outside this run. Any source or Book
changes, package implementation, integration, release assignment, push or
publication require a separate decision. Durable evidence belongs in the owning
slice's artifacts.

The focused audit's native, public/staged, actual browser and cold macro
observations are linked from the [Arc01 plan](arc01-adt-capability-audit/arc-plan.md).
They establish a narrower static guarantee than an unconditional "every match"
promise. Incorrect reachable-arm warnings and the Boolean documentation
mismatch need review. The audit captured the current acceptance of
partial structural matches. The disclosed empty Python invocation violates the
execution policy and is not waived; independent evidence used no Python. Neither audit
closure nor a planning commit closes this project’s broader review and
definition of done.

The Operator accepted uniform coverage for closed ADTs and explicit fallbacks
for open values on 2026-12-14. The
[exhaustiveness contract](artifacts/exhaustiveness-contract.md) records the
subject evidence rules and future acceptance cases. Current compiler behavior
is preserved in the audit. Implementation remains on hold.

## Version history

- 2026-12-27 v1.64 — Record the sequencing decision and retain outstanding compiler work.
- 2026-12-23 v1.63 — Route the composition questions to Project21 and retain the Arc06 decision point.

- 2026-12-23 v1.62 — Submit the S01 reader, explicit controls and draft decisions for review.

- 2026-12-23 v1.61 — Promote AD-08 and open Arc06 S01.

- 2026-12-23 v1.60 — Close Arc05 privately and record the AD-08 verdict.

- 2026-12-23 v1.59 — Promote the immutable ADT default and open the integrated Arc05 review.

- 2026-12-23 v1.58 — Record M3 promotion, immutable constructors and the private library rebuild.

- 2026-12-23 v1.57 — Record the private M3 rehearsal and separate default activation.

- 2026-12-23 v1.56 — Promote M2 and narrow M3 to the current pre-release graph.

- 2026-12-23 v1.55 — Record the verified imported helper subset and retain the M3 package comparison.

- 2026-12-23 v1.50 — Promote the import graph and versioned readers, then open producer verification.
- 2026-12-23 v1.49 — Record private M1 reader acceptance and the opt-in browser decision.
- 2026-12-22 v1.48 — Receive the accepted v1 reader and keep generic module work open.
- 2026-12-22 v1.47 — Receive C2 promotion and M1 entry review.
- 2026-12-22 v1.46 — Receive C2 local evidence and preserve module gates.
- 2026-12-22 v1.45 — Receive C1 promotion and open the C2 handoff.
- 2026-12-22 v1.44 — Accept local generic definitions, direct calls and single-instance storage privately.
- 2026-12-22 v1.43 — Open the local callable handoff.

- 2026-12-22 v1.42 — Close Arc04 locally on the corrected compiler.

- 2026-12-21 v1.41 — Record promotion of the L1/L2 compiler and paired Book.
- 2026-12-21 v1.40 — Record private L2 construction and Book evidence for PA-02/05.
- 2026-12-21 v1.39 — Hand PA-02/05 to local parametric construction.
- 2026-12-21 v1.38 — Record private L1 declaration evidence and the L2 entry constraint.
- 2026-12-21 v1.37 — Record the L0 release baseline and paired Book deployment.
- 2026-12-20 v1.36 — Record the private L0 pair and retain PA and PG delivery gates.
- 2026-12-20 v1.35 — Accept S04 and authorize both L0 corrections.
- 2026-12-20 v1.34 — Route the integration proposal and the Chapter 10 producer lesson.
- 2026-12-20 v1.33 — Accept the frozen outer case and versioned transition.
- 2026-12-20 v1.32 — Return the shallow case proposal and preserve effects as future research.
- 2026-12-20 v1.31 — Accept the callable contract and insert S03a before integration.
- 2026-12-20 v1.30 — Present the proposed callable rules, private Book and release controls.
- 2026-12-20 v1.29 — Record Option A, reserve the future clause position and open S03.
- 2026-12-20 v1.28 — Present the S02 binding and application proposal with the return-annotation migration finding.

- 2026-12-20 v1.27 — Record Arc10's verified local baseline and its consumer obligations.

- 2026-12-19 v1.26 — Register the Project03 Arc10 dependency and its limits.

- 2026-12-19 v1.25 — Accept the Arc03 S01 research handoff and retain the
  design, implementation and paired Book obligations.

- 2026-12-19 v1.24 — Authorize the Arc03 S01 audit and independent review.

- 2026-12-19 v1.23 — Incorporate the approved first type-system scope,
  inference, runtime, interface and propagation controls. Tie the shared
  example and prelude migration to the receiving plans and ledgers.

- 2026-12-19 v1.22 — Operator requests a concrete roadmap for deferred
  parametric types. Add Arcs03–06 and open corresponding composition
  criteria for the type contract, local ADTs, generic callable/module
  capability and the optional Result/Option propagation consumer.
  Preserve existing Arc01/02 and Project03 ownership and every original
  acceptance obligation. Implementation scopes and release assignment
  remain for later decisions.

- 2026-12-15 v1.21 — Record the verified promotion of the direct `:any`
  fallback rule and its paired Book updates.

- 2026-12-15 v1.20 — Record local S26 acceptance and its measured migrations,
  preserving broader research and publication gates.

- 2026-12-15 v1.19 — Record S26's Operator-approved narrow enforcement,
  measured migrations and expanded six-file Book scope through local close.

- 2026-12-15 v1.18 — Record S26's reconciled census, concrete compatibility
  footprint and held implementation/Book ownership decision.

- 2026-12-15 v1.17 — Record Project03 S26's census-only opening and concrete
  migration/Book proposal checkpoint, retaining the pre-enforcement review gate.

- 2026-12-15 v1.16 — Record Project03 Arc01 S25's verified compiler and Book
  promotion in the cross-project ADT sequence.

- 2026-12-14 v1.15 — Record S25's local native closed-family and six-file Book
  acceptance, actual independent gates and roadmap status; retain the broader
  contract, library/research, human and publication gates.

- 2026-12-14 v1.14 — Accept Project03 S25's narrow proof gate and advance
  the paired native/Book delivery, with broader/human/promotion gates held.

- 2026-12-14 v1.13 — Open Project03 S25's ordered proof/migration and native
  enforcement/Book gates at refreshed e4; independent Gate A precedes activation.

- 2026-12-14 v1.12 — Scope the approved contract's native closed-subject
  positions delivery in Project03 Arc01 S25, including proof/compatibility,
  migration and Book obligations. Record promoted warning pair; later gates held.

- 2026-12-14 v1.11 — Record S24's independently accepted local structural
  warning/Book §5 pair; retain open-fallback/public/migration/library and
  higher-scale gates, with no promotion or next opening.

- 2026-12-14 v1.10 — Record S24 local implementation authority and checked
  source-pin refresh; no broader policy, publication or library opening.

- 2026-12-14 v1.9 — Scope the structural warning/Book §5 handoff in
  Project03 Arc01 S24 after promoted S23. Keep future open-value enforcement,
  library work and public/ABI scope separate and unstarted here.

- 2026-12-14 v1.8 — Record Project03 Arc01 S23's independently accepted
  guard component and Book §4 pair, retaining the structural candidate,
  all broader research/library/coverage work and promotion gates.

- 2026-12-14 v1.7 — Project03 Arc01 S23 opens only the guard-warning
  component with paired Book §4; structural diagnostics and all library and
  wider coverage candidates retain their original held scope.

- 2026-12-14 v1.0 — Open the cross-project ADT research home and record the
  current-support audit, backlog reconciliation and standard-library comparison.
- 2026-12-14 v1.1 — Record the Operator's focused exhaustiveness audit scope,
  selected Autonomous Mode contributors and explicit stop before fixes; Arc01
  Slice02 preserves the broader original census as pending work.
- 2026-12-14 v1.2 — Arc01 Slice02 delivered independently reproduced focused
  exhaustiveness findings, including actual browser and cold macro roles.
  Preserve the broader census, synthesis, full initial-review gates and the
  Operator's review-before-fixes endpoint.
- 2026-12-14 v1.3 — Record the agreed exhaustiveness contract, evidence for
  closed subjects and future acceptance cases. Keep implementation on hold.
- 2026-12-14 v1.4 — Link the design-only Option/Result proposal and its
  qualified ADT, module-interface and generic-signature dependencies.
- 2026-12-14 v1.5 — Require a readable, verified Lykn Book update in each
  future implementation plan and pair its acceptance with the source.
- 2026-12-14 v1.6 — Link the proposed Project03/11 implementation sequence,
  current compiler prerequisites, parallel opportunities and Book deliverables.
