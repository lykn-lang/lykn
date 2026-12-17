---
project: project03-language-evolution
arc: arc04-qualified-adts
slice: slice10-typed-boundary-prerequisites
status: closed
version: "1.56"
depends-on: [slice08-native-resolved-owner-case-unit, slice09-public-resolved-owner-case-unit]
---

# Typed guard and boundary prerequisites

2026-12-17. The [bounded handoff to S11](closing-report.md) is closed.
The [promotion receipt](artifacts/d28-promotion.md) records D28 on
`release/0.6.x` at `538b90af` with D27 and D29, and paired Book `main`
at `37cf4340`. Five Book sections were checked against the compiler.
Arc04 retains the deferred TB-02 shapes and the close records the
separate S11–S13 and Arc06 responsibilities.

[Delivery 28](cc-prompt-iteration28.md) opened work on the approved two
selections from one iterator in named synchronous generators, from
published `d7ab04f4`. The source and Book have dedicated task worktrees.
D27 remains separately owned. The native per-element preparation and
public origin-based plan support the bounded design in the issued prompt.
The frozen witness, nearby holds, and resume/close controls discriminate
the chosen implementation. Luna 6 High authors and Sol 6.1 High reviews.

The [D28 delivery receipt](artifacts/two-selections-one-iterator-delivery.md)
records the verified compiler `7c939a36`, Book `7f130e1`, and the remaining
Slice 10 boundaries at that checkpoint.
The [independently verified rebase](artifacts/two-selections-one-iterator-rebase.md)
accepts compiler `96ab9222` on published `2f15f7cb` and Book
`422d91ea` on `8fa1a55d`. The paired replay preserves D27/D29
and the original D28 behavior. Both rebased commits have dedicated
local task branches.

2026-12-14. Opened from independently validated and published
`release/0.6.x` at `7a5db68775731931c081119860bc5557715a4cdc`
(tree `3533955391cfd259c95e7c7e3f5613b960f708fa`).
[S09 release evidence](../slice09-public-resolved-owner-case-unit/artifacts/release-public-owner-case-promotion.md)
records the four patch-equivalent commits and the concurrent native
guard-aware match fix. Source work belongs on `codex/adt-typed-boundaries`
in `.worktrees/contract-predicate-lowering`. Use Autonomous Mode with
Luna 6 High implementing and Sol 6.1 High independently reviewing. Fetch
GitHub before source commits, retain exact evidence, and integrate by
fast-forward under separate release authorization.

The [S10 release promotion](artifacts/release-s10-promotion.md) published
both accepted checkpoints at `62120687` after independent revalidation
on the current release. Work continues in the same source worktree on
`codex/adt-typed-boundaries-06`, preserving the original published
task branch. [Delivery 02](cc-prompt-iteration02.md) opens the formal
parameter proof with Luna 6 High and independent Sol 6.1 High.
The [formal-parameter proof](artifacts/formal-parameter-proof.md)
records the independently reproduced scope discriminator and generator
setup mechanism. Formal-parameter code generation remains open.
[Delivery 03](cc-prompt-iteration03.md) starts from the refreshed release
and corrects the native binding facts for defaults below a formal
destructuring pattern, a prerequisite for using existing lexical
ownership in ordinary-callable lowering.
The [ordinary lowering design](artifacts/ordinary-formal-lowering-design.md)
identifies where to reuse the expanded binding facts and gives the
independent live-binding, rest and constructor witness.
[Delivery 03 verification](artifacts/nested-default-binding-prerequisite.md)
accepts the native prerequisite at `e4d431b7`. The checked and stripped
production lowering remains the next TB-02 implementation outcome.
The accepted binding prerequisite has since fast-forwarded to
`release/0.6.x` at `e4d431b7`. [Delivery 04](cc-prompt-iteration04.md)
implements and verifies the ordinary callable stage on that base.
Delivery 04 uses two Luna 6 High implementation contexts for the
disjoint native and public compiler paths. They share the Source
fixture and the combined validation gate. Sol 6.1 High reviews
the integrated result independently.
[Delivery 04 verification](artifacts/ordinary-callable-delivery.md)
accepts the ordinary projection at `d0249127`. Generator, async,
and iterator-crossing formal setup remain open under TB-02. The
existing TB-03 and wider composition obligations still apply.
[Delivery 05](cc-prompt-iteration05.md) starts async object-path
projection on the accepted ordinary checkpoint. The lexical-body
increment uses Luna 6 High for the two compiler paths and Sol
6.1 High for independent review.
[Delivery 05 evidence](artifacts/async-callable-delivery.md)
records the async checkpoint on `codex/adt-typed-boundaries-07`,
based on published `release/0.6.x` at `c6593d20`. Eligibility covers
single-clause async `func` and `fn` with a supported typed object path
and no own hoisted body declarations. Async hoists, generators and
typed projections reached through array iteration remain open.
[Release promotion](artifacts/release-formal-projection.md)
published these ordinary and bounded async increments on
`release/0.6.x` at `5edc13c3` after independent validation
in the release checkout.
[Delivery 06](cc-prompt-iteration06.md) opens async body hoists
from `5edc13c3` in the existing task worktree on
`codex/adt-typed-boundaries-08`. Luna 6 High implements and
Sol 6.1 High independently reviews. The original async callable
owns parameter initialization and promise settlement. The
body block supplies the separate hoist environment using exact
declaration ownership and a copied parameter only where the
original body binding requires it.
[Delivery 06 verification](artifacts/async-body-hoist-delivery.md)
accepts `14ead3cd` for scalar statement vars and unique direct body
functions. The corrected public route checks the writer's declaration
position before rewriting. Catch-name overlaps, destructured vars,
loop-header vars and duplicate direct functions retain the existing
route.
[Release promotion](artifacts/release-async-hoist-promotion.md)
fast-forwarded `release/0.6.x` to `14ead3cd` after independent
release-checkout validation.
[Delivery 07](cc-prompt-iteration07.md) opens destructured and C-style
loop-header vars on `codex/adt-typed-boundaries-09` at promotion
pin `14ead3cd`. Luna 6 High implements and Sol 6.1 High reviews.
Both compiler routes retain one rewrite for each declarator and
derive its body bindings from the original binding occurrences.
The baseline confirms once-only defaults, one loop binding and
the initializer-less destructuring error. The original async
callable still owns suspension and promise adoption.
[Delivery 07 verification](artifacts/async-destructured-loop-vars-delivery.md)
accepts `308a161e` for initialized destructured vars and immediate
C-style loop initializers. The native writer now handles membership
expressions in these initializers, including in stripped output.
Catch-name overlaps, duplicate direct functions, generator callables
and typed formal projections through array iteration remain open.
[Release promotion](artifacts/release-pattern-vars-promotion.md)
fast-forwarded `release/0.6.x` to `308a161e` after independent
release-checkout validation.
[Delivery 08](cc-prompt-iteration08.md) opens simple catch-name
overlaps and duplicate direct functions on
`codex/adt-typed-boundaries-10` at release pin `308a161e`.
Luna 6 High implements and Sol 6.1 High reviews. Frozen Source
and explicit lowering agree on the caught write target and
last direct function. The assignment keeps catch conflicts
rejected where required and preserves syntax checking of earlier
duplicate declarations.
[Delivery 08 verification](artifacts/async-catch-function-delivery.md)
accepts `fce60746` for simple catch-name overlaps and duplicate direct
functions. The last declaration wins with its original callable kind,
and the earlier declarations still receive syntax checks. Generated
var seeds that would collide with a differently spelled direct
function keep the original lowering. The checkpoint was subsequently
[published](artifacts/release-catch-functions-promotion.md) at
`a9fe9cf0`. Generator callables and iterator-crossing formals
remain open under TB-02.

[Delivery 09 verification](artifacts/generator-formal-delivery.md)
accepts bounded checked generator object formals at `a1145d81`
over the published void increment at `c12e0da7`. The
[release promotion](artifacts/release-generator-formals-promotion.md)
records independent release-local validation, publication, and
the subsequently discovered hosted test-cache failure.
The [test harness repair](artifacts/release-generator-cold-ci-repair.md)
passed independent cold-cache validation and all six GitHub jobs at
`6f1376ba`, now published on `release/0.6.x`.
Named, anonymous, synchronous and async
generators retain call-time setup and first-resume guards.
Delivery 09 left defaults, source rest, formal/body conflicts and typed
selection through iteration open. The independently published
void placement and Book receipts retain their own scope.

[Delivery 19](cc-prompt-iteration19.md) opens generator defaults
and live parameter bindings from `a1145d81` in the existing task
worktree on `codex/adt-typed-boundaries-12`. Luna 6 High implements
and Sol 6.1 High reviews. The setup arrow keeps real lexical
bindings and native default evaluation. Own static accessors give
the original generator body live access to the same bindings.
Source rest, typed iterator-crossing projection and unproved
binding conflicts remain separately held.

[Delivery 19 verification](artifacts/generator-live-defaults-delivery.md)
accepts `8c687e54` over the hosted-green release repair. Supported
default closures and generator bodies share live parameter bindings.
Native, public, browser, fragment, kernel transport and the cold
materialized compiler pass. TB-02 remains open for the held formal
families and the inherited native default macro-expansion gap.
The [release promotion](artifacts/release-live-defaults-promotion.md)
published `8c687e54` on `release/0.6.x` after fresh validation.
All six hosted jobs passed.

[Delivery 20](cc-prompt-iteration20.md) opens the native default
repair on `codex/adt-typed-boundaries-13`. Luna 6 High implements
and Sol 6.1 High reviews. The baseline reproduces skipped value
lowering in nested generators, simple ordinary formals, and an
overloaded array default after successful user macro expansion.
[Delivery 20 verification](artifacts/native-default-value-lowering.md)
accepts the shared repair at `c04a4660`. The original nested
default program passes native checked, stripped and kernel-writer
routes. The task branch is published. Remaining TB-02 work includes
generator rest, discard staging, formal/body overlaps and typed
projection through iteration.
The [release promotion](artifacts/release-native-defaults-promotion.md)
published `c04a4660` on `release/0.6.x` after fresh validation.
All six hosted jobs passed.

[Delivery 21](cc-prompt-iteration21.md) opens generator rest
parameters on `codex/adt-typed-boundaries-14`. Luna 6 High implements
and Sol 6.1 High reviews. The mechanism witness captures the original
extra argument values before source effects and initializes the live
rest binding after the earlier source formals.

[Delivery 21 verification](artifacts/generator-rest-delivery.md)
accepts `3243dd68` on the published task branch. It covers a trailing
named rest and intact nested array rest at the existing projection
boundary. Checked guards still run at first resume. Generator discard
staging, owned redeclarations, typed projection through iteration and
unproved roles remain open under TB-02.
The [release promotion](artifacts/release-generator-rest-promotion.md)
published `3243dd68` with all six hosted jobs green.

[Delivery 22](cc-prompt-iteration22.md) opens generator discard staging
from the published D21 release on `codex/adt-typed-boundaries-15`.
Luna 6 High implements the native and public paths. Sol 6.1 High
independently verifies their composition in Autonomous Mode.
[Delivery 22 verification](artifacts/generator-discard-delivery.md)
accepts `94d40c3b` on the published task branch. Scalar, object,
array and rest discards preserve call-time setup and use their own
first-resume checks. TB-02 is open for owned formal/body redeclarations,
typed projection through iteration, and unproved binding roles.
The [release promotion](artifacts/release-generator-discard-promotion.md)
published `94d40c3b` with all six hosted jobs green.

[Delivery 23](cc-prompt-iteration23.md) opens scalar body var and
unique direct function redeclarations on the published `94d40c3b`
baseline, on `codex/adt-typed-boundaries-16`. Luna 6 High implements
the native and public paths and Sol 6.1 High reviews independently.
The call-time witness preserves each covered body var's initial value,
including when a default closure changes the parameter before resume.
The [parallel D19 binding proof](artifacts/generator-live-binding-proof.md)
also records this discriminator for the fixed named synchronous witness.
[Delivery 23 verification](artifacts/generator-body-hoist-delivery.md)
accepts `b131ac88` on the published task branch. The original hoisted
body var receives its call-time seed before the guards, and a unique
direct function keeps its original precedence. Wider overlapping
declaration sites, typed projection through iteration and other
unproved binding roles remain open under TB-02.
The [release promotion](artifacts/release-generator-body-hoist-promotion.md)
published `b131ac88` with all six hosted jobs green.

[Delivery 24](cc-prompt-iteration24.md) opens one bounded generator
iterator crossing from published `b131ac88`, on
`codex/adt-typed-boundaries-17`. Luna 6 High implements the native
and public paths and Sol 6.1 High independently reviews. A native
array assignment delivers the selected value to a private setter,
with the original getter and iterator effects at call time and the
selected-parent guard at first resume.
[Delivery 24 verification](artifacts/generator-iterator-projection-delivery.md)
accepts `42149063` on the published task branch for one bounded
generator iterator crossing, including an anonymous async witness.
Wider iterator geometry, defaults and rest among crossed formals,
typed discards and overlapping body declarations on this new path,
and ordinary callable iterator crossings remain open under TB-02.
The [release promotion](artifacts/release-generator-iterator-promotion.md)
published `42149063` with all six hosted jobs green.

[Delivery 25](cc-prompt-iteration25.md) opens that same bounded shape
for ordinary single-clause callables on `codex/adt-typed-boundaries-18`,
from published `42149063`. Luna 6 High implements the native and
public paths and Sol 6.1 High independently reviews. The ordinary
callable runs setup and iterator closing before the selected-parent
guard, precondition and body. Its async variant owns the rejection.
[Delivery 25 verification](artifacts/ordinary-iterator-projection-delivery.md)
accepts `67f0e90d` on the published task branch. It covers bounded
single-clause `func` and `fn` and their async forms through the shared
iterator setup. Wider iterator geometry, defaults/rest and overlapping
declarations on the crossed paths, and multi-clause iterator projection
remain open under TB-02.
The [release promotion](artifacts/release-ordinary-iterator-promotion.md)
published `67f0e90d` with all six hosted jobs green.

[Delivery 26](cc-prompt-iteration26.md) opens the same bounded iterator
shape inside the winning clause of a multi-clause function, from
published release `67f0e90d`. Dispatch remains responsible for selecting
the clause. Only the selected clause reads the iterator and checks the
captured parent value. The original immutable clause bindings and
contract order are part of the acceptance evidence.
[Delivery 26 verification](artifacts/multi-clause-iterator-projection-delivery.md)
accepts `d7ab04f4` on the published task branch. Independent replay
confirms the captured guard value, selected-clause isolation,
dispatch, and held shape controls. Wider iterator geometry and
unproved binding roles remain open under TB-02.
The [release promotion](artifacts/release-multi-clause-iterator-promotion.md)
published `d7ab04f4` with all six hosted jobs green.

[Delivery 27](cc-prompt-iteration27.md) opens one fixed typed
positional discard in the bounded iterator formal of an ordinary
single-clause callable on `codex/adt-typed-boundaries-20`, from
published release `d7ab04f4`. It preserves the typed discard's value
read, private identity and guard order. Bare elision still advances
without reading the value. Luna 6 High implements and Sol 6.1 High
independently reviews.
[Delivery 27 verification](artifacts/ordinary-typed-iterator-discard-delivery.md)
accepts `c47022a7` on the published task branch. Runtime evidence
preserves private discard identity, guard order, async rejection
and the existing held generator and selected-clause shapes.
The [independent D27 rebase](artifacts/ordinary-typed-iterator-discard-rebase.md)
accepts patch-equivalent `5c53f3f7` on published release `c1b83f64`.

[Delivery 29](cc-prompt-iteration29.md) opens the same single typed
positional discard in the existing bounded iterator setup of a
winning multi-clause arm. It starts on `codex/adt-typed-boundaries-21`
from verified `5c53f3f7`. Luna 6 High implements and Sol 6.1 High
independently reviews. The separately recorded D28 generator and
Book work retains its own integration path.
[Delivery 29 verification](artifacts/selected-typed-iterator-discard-delivery.md)
accepts `2f15f7cb` on the published task branch. Exact replays prove
selected-clause iterator isolation, private discard identity and
unchanged source binding immutability. Wider shape and generator
composition questions remain under TB-02.
The [D27/D29 release promotion](artifacts/release-selected-typed-iterator-discard-promotion.md)
published `2f15f7cb` and passed all six hosted jobs. The
[D28 rebase assignment](artifacts/d28-rebase-assignment.md) pairs
the recovered compiler and Book work on their current bases after
that gate.

Luna completed the source and fixture intake. Sol independently checked
the source and Book pins, existing predicate and assertion paths, and
the opening scope. The prompt includes the named first-delivery paths
and the repository's Lykn evidence-tooling policy from that review.

## Current assignment and resumption

The Operator resumed the remaining S10 work on 2026-12-15 with
Luna 6 High CC and Sol 6.1 High CDC. The local resumption used
`codex/adt-typed-boundaries-11` in the named source worktree, composed at
`70db112d703b360a7735f8223c42ad25c674974b` on verified release `425d4c2d`.
Book work has a dedicated branch at `72fd7b4b`. The
[resumption receipt](artifacts/resumption-2026-12-15.md) records the exact
pins, preserved checkpoint, planning recovery and independent baseline gates.

The Operator paused the [local D09 evidence brief](cc-prompt-iteration09-paused-evidence.md)
and [D10](cc-prompt-iteration10.md) to reconsider the approach and prompt
construction. Both contexts stopped before producing runtime mechanism evidence.
The independently published [D09 generator brief](cc-prompt-iteration09.md)
and the paused local brief retain their original text and distinct provenance.

The [delivery 13](cc-prompt-iteration13.md) repair of
[delivery 11](cc-prompt-iteration11.md) corrected the async observer, evidence
attribution, coverage labels and scoped command receipts. CDC and root
independently reproduced the corrected matrix.

The corrected [inventory is independently accepted](artifacts/formal-inventory-acceptance.md)
as representative evidence. [Delivery 15](cc-prompt-iteration15.md) supplied a
static comparison, but its capture recommendation lacks worked binding/storage
dataflow and its iterator ranking lacks evidence. It is not accepted as a design.
The [delivery 16](cc-prompt-iteration16.md) native assignment-setter primitive
is independently accepted within the existing witness budget. The
[evidence checkpoint](artifacts/evidence-phase-checkpoint.md) records CDC/root's
hold on production edits. Source binding storage, TDZ, live defaults, rest and
the distinct generator encoding remain unproved. Void admission awaits the
Operator's decision as recorded at that checkpoint. The primitive authorizes
no emitter change. At that checkpoint, generator/iterator
production was held. Delivery 09 subsequently accepts the
bounded generator increment described above. The broader live
binding and iterator requirements remain open.
[Delivery 12](cc-prompt-iteration12.md) gives the existing void preparation
context a shorter separate evidence task. It retains its direct grep capture
and prepares ordinary Book modules for review. Neither assignment authorizes
tracked compiler or Book edits. Void admission requires a scoped policy
decision at that time. Generator and iterator-crossing TB-02 obligations remain open.

Duncan explicitly approved the documented contextual return-only void rule in
checked and stripped builds, preserving explicit returns. The focused
[D17](cc-prompt-iteration17.md) increment is
[independently accepted locally](artifacts/void-admission-acceptance.md) at
source `4b951146`, following implementation `893c7f90` and a test-only Clippy
repair. The selected Luna 6 High Rust CC implemented it and Sol 6.1 High CDC
reproduced the canonical and behavioral gates. The Operator subsequently
authorized [publication of the void increment](artifacts/release-void-promotion.md)
to release `c12e0da7` and Book `28d1e050`. TB-03 is done.

The directly applicable Book void delta owns only
`src/part2/chapter5/2-type-keywords.md` and `src/part2/chapter7/1-func.md`, starting
from local `dad3b23de`. It clarifies implicit versus explicit returns and the
checked/stripped source-admission rule, with runnable evidence and final re-pin.
It preserves accepted sections 10.2/14.3 and has separate authoring ownership.

[D18](cc-prompt-iteration18.md) delivered that Book delta at local `7f1def67`.
Final runtime and four-page fence checks are pinned to the accepted compiler.
Configured HTML and EPUB and root's in-app review passed, with the later
prose-only clarification separately verified in the final rendered formats.

[Delivery 14](cc-prompt-iteration14.md) authors the independently useful two
Book lessons after D12 module review and root runtime replay. It owns only
the two approved Book paths and activates no compiler policy. D18 has now
re-pinned those unchanged lessons to source `4b951146`.

The [early Book leg is independently accepted](artifacts/book-lessons-acceptance.md)
at local Book commit `dad3b23de` against source `70db112d`. The task-owned preview
is stopped. This does not close TB-04 or accept a compiler design or void policy.

### Assignment history

The historical prompts and their original source contexts remain unchanged.
Their delivery records retain the individual issue and verification history.

| Assignment | Predecessor | Reason and disposition |
| --- | --- | --- |
| `cc-prompt.md` | none | Builtin predicates, accepted under TB-01 |
| `cc-prompt-iteration01.md` | initial | Selected clause projection, accepted |
| `cc-prompt-iteration02.md` | iteration01 | Formal mechanism proof, accepted as feasibility evidence |
| `cc-prompt-iteration03.md` | iteration02 | Native default binding prerequisite, accepted |
| `cc-prompt-iteration04.md` | iteration03 | Ordinary callable projection, accepted |
| `cc-prompt-iteration05.md` | iteration04 | Bounded async projection, accepted |
| `cc-prompt-iteration06.md` | iteration05 | Async body hoists, accepted |
| `cc-prompt-iteration07.md` | iteration06 | Destructured and loop vars, accepted |
| `cc-prompt-iteration08.md` | iteration07 | Catch overlaps and direct function duplicates, accepted task checkpoint |
| `cc-prompt-iteration09.md` | iteration08 | Checked generator brief already published alongside the D08 checkpoint |
| `cc-prompt-iteration09-paused-evidence.md` | iteration08 | Local D09 evidence brief, paused by the Operator before mechanism execution |
| `cc-prompt-iteration10.md` | local D09 evidence brief | Issued 2026-12-15, paused after reads and direct candidate search |
| `cc-prompt-iteration11.md` | local D09 evidence brief | Issued 2026-12-15 after reset, returned for evidence correction |
| `cc-prompt-iteration12.md` | iteration10 | Issued 2026-12-15 after reset, modules reviewed, void policy remains proposed |
| `cc-prompt-iteration13.md` | iteration11 | Issued 2026-12-15, corrected inventory independently accepted |
| `cc-prompt-iteration14.md` | iteration12 | Issued 2026-12-15, local Book leg accepted and re-pinned with D18 |
| `cc-prompt-iteration15.md` | iteration13 | Issued 2026-12-15, static constraints received, design not accepted |
| `cc-prompt-iteration16.md` | iteration15 | Issued 2026-12-15, host primitive independently accepted, production held |
| `cc-prompt-iteration17.md` | iteration16 | Issued 2026-12-15 after explicit void decision, independently accepted at `4b951146` |
| `cc-prompt-iteration18.md` | iteration17 | Issued 2026-12-15, paired void Book delta accepted at `7f1def67` with final compiler re-pin |
| [D30](cc-prompt-iteration30.md) | D28 and rebased D27 | Composed and verified the compiler and Book on the first release pin |
| [D31](cc-prompt-iteration31.md) | D30 | Replayed D28 on the release containing D29 and independently reverified the handoff |

## Outcome

Make the existing typed value boundaries agree where native and public
Source admit the same construct. Builtin keyword guards use the same
value tests. A nested typed selector checks the value actually selected,
with one evaluation of an observable projection and stable ordering of
defaults, errors and body effects. Decide the behavior of existing
`:void` positions explicitly and preserve the current checked and
stripped surfaces. Carry the proofs to nominal guard activation in S11.

The [S01 contract](../slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md)
and [owner-unit preparation notes](../slice03-local-qualified-nominal-core/artifacts/b2b-owner-unit-preparation.md)
retain the lexical and value-extraction obligations from LC-04/05.
[S08](../slice08-native-resolved-owner-case-unit/closing-report.md) and
[S09](../slice09-public-resolved-owner-case-unit/closing-report.md) supply
the actual native and public owner facts. These are available to later
nominal consumers without expanding the current builtin work.

## Sequence

1. Deliver builtin runtime guard parity for `:symbol`, `:bigint` and
   `:promise` through the existing predicate builders. The
   [first assignment](cc-prompt.md) is limited to this deliverable.
2. Fix admitted nested typed parameter projections in both emitters.
   [Delivery 01](cc-prompt-iteration01.md) starts inside selected
   multi-clause `func` bodies, where initialization already occurs
   at that boundary. It captures object selections in their existing
   order and retains the broader formal-parameter and iterator work.
   The [design intake](artifacts/nested-projection-design.md) and
   [baseline replay](artifacts/nested-projection-baseline.tar.gz)
   distinguish the two implementation problems.
   Distinguish an external selector key from the captured value and
   from names introduced by the nested pattern. Use actual source
   occurrences and supported roles. Confirm the guard, projection,
   default, and exception ordering on both sides before implementing
   this assignment. Preserve the existing support boundary for
   simple-multi default and rest parameters.
3. Reconcile `:void` admission and behavior in existing positions,
   verify checked versus native stripped behavior and the supported
   public/browser/embedded routes, and close the combined evidence.
   Route qualified constructors, nominal matching and guards to S11.
   S12 owns public declarations and consumers, and S13 owns trusted
   initialization. Arc06 retains API and documentation audit.

## Guide and Book delivery

At opening, Book `origin/main` is `26267637b77ca84429738314f0c92c231f564b3f`.
Chapter 10 §2 (`src/part2/chapter10/2-type.md`) will teach actual
constructor-field guard behavior and the supported assertion modes.
Chapter 14 §3 (`src/part3/chapter14/3-library-patterns.md`) will cover a
checked JavaScript interoperability example and an admitted nested
boundary failure. Luna authors and Sol reviews these changes against
the eventual independently accepted S10 compiler and synced Book base.
Run the affected executable fences through the Book's normal toolchain
and record significant output, diagnostics, and rendered readability.
Check corresponding Lykn and authoring guide claims as the behavior
lands. S11 supplies nominal examples and the broader audit remains with
Arc06.

## Version history

- 2026-12-17 v1.56. Publish the verified D28 compiler and Book pair and
  close the bounded S11 handoff. Defer the remaining TB-02 geometries
  with explicit re-entry criteria.
- 2026-12-17 v1.55. Independently accept the rebased D28 compiler
  and Book pair after green hosted D27/D29 release validation.
- 2026-12-17 v1.55. Close the bounded D27–D29 composition and S11 handoff,
  defer the remaining TB-02 geometries with explicit re-entry criteria,
  and record the compiler and Book publication status.
- 2026-12-17 v1.54. Record the D27/D29 release validation and the paired
  D28 rebase assignment in published planning at `ad252ae1`.

- 2026-12-16 v1.53. Accept selected-clause typed positional discard
  projection after independent replay on the latest release base.

- 2026-12-16 v1.51. Record independent acceptance of one typed
  positional discard in an ordinary iterator formal.

- 2026-12-15 v1.48. Independently accept and publish the bounded
  selected-clause iterator checkpoint on its task branch.

- 2026-12-15 v1.36. Publish the default-lowering checkpoint on the
  independently validated release. Open the generator rest work
  from that exact source pin.

- 2026-12-15 v1.35. Accept native Source default value lowering at
  `c04a4660`. Record the original nested macro regression, independent
  checked/stripped comparisons and the remaining TB-02 cases.

- 2026-12-15 v1.34. Publish the bounded live-default checkpoint
  on the independently validated release. Open the native default
  value-lowering repair in TB-02 from that exact pin.

- 2026-12-15 v1.33. Record the green hosted CI repair and accept the
  bounded generator live-default implementation on its task branch.
  Preserve the inherited native default macro-expansion finding and
  the remaining TB-02 cases.

- 2026-12-15 v1.32. Record checked generator release promotion and
  the hosted cold-cache finding. Open generator defaults and live
  parameters with concrete storage, call-time setup and exact
  Source binding read/write requirements.

- 2026-12-15 v1.31. Accept bounded checked generator formal projection
  on the task branch after independent rebase validation with the
  published void increment. Preserve both earlier held candidates,
  the separate planning history and remaining TB-02 boundaries.

- 2026-12-15 v1.30. Publish the void compiler increment and its two Book
  sections. Reconcile the local resumption history with the previously
  published catch/function release and generator brief.

- 2026-12-15 v1.29. Accept contextual void admission and its paired Book
  delivery locally. Close TB-03 while retaining the generator, iterator and
  wider S10 composition and handoff obligations.

- 2026-12-15 v1.28. Author the directly related void Book clarification on
  two separate paths with final checks tied to the accepted compiler candidate.

- 2026-12-15 v1.27. Record Duncan's explicit void admission decision and open
  its focused implementation and directly related Book delta without reopening
  generator/iterator work or granting publication authority.

- 2026-12-15 v1.26. Accept the host primitive and record the concrete
  production design boundary without another proof or implementation prompt.

- 2026-12-15 v1.25. Accept the independently reviewed early Book leg while
  retaining final composition and compiler policy obligations.

- 2026-12-15 v1.24. Keep design unaccepted and test one concrete native
  iterator callback primitive within the existing comparison witness budget.

- 2026-12-15 v1.23. Accept corrected representative inventory and compare
  designs independently before any emitter mutation.

- 2026-12-15 v1.22. Author reviewed constructor-field and ordinary nested
  boundary Book lessons independently of compiler design and void policy.

- 2026-12-15 v1.21. Return the initial inventory for focused evidence
  correction without extending the topology search or enabling product changes.

- 2026-12-15 v1.20. Preserve the Operator pause and issue the approved reset.
  Inventory actual formal positions independently of mechanism generation,
  shorten the separate void/Book preparation, and retain product mutation holds.

- 2026-12-15 v1.19. Add a separate read-only void-placement and Book
  preparation lane while D09 resolves the generator mechanism. Product edits
  remain held until the corresponding implementation assignment.

- 2026-12-15 v1.18. Resume the accepted D08 composition on the current
  release, retain the restored published history, and issue evidence-first
  D09 before generator production lowering. The full remaining S10 and
  paired Book obligations remain open.

- 2026-12-14 v1.0. Open S10 from the published S09 composition and prepare
  builtin runtime parity as the first independently reviewable delivery.
- 2026-12-14 v1.1. Include
  `crates/lykn-cli/tests/contract_predicate_lowering.rs` in the first
  delivery's named test paths. It runs the existing assignment's shared
  fixture through actual native checked and stripped compilation and
  execution. The three approved production paths remain the same.
- 2026-12-14 v1.2. Independently accept the builtin runtime predicate
  checkpoint. Open the contained multi-clause object projection
  increment. Keep broader formal-parameter and iterator paths in
  TB-02, and preserve the separate overload-selection evidence.
- 2026-12-14 v1.3. Independently accept the selected clause-body object
  increment at `d3e130c0`. Preserve exact initialization and guard
  evidence. Continue TB-02 with the formal-parameter and iterator
  paths through the existing design boundary, followed by TB-03 and
  paired Book and guide work.
- 2026-12-14 v1.4. Publish the two accepted increments after rebased
  release validation and open the TB-02 formal-parameter proof. Retain
  the callable, iterator, and later composition requirements.
- 2026-12-14 v1.5. Record the ordinary parameter/body scope and generator
  formal-phase mechanism proofs, preserving the implementation and
  iterator obligations.
- 2026-12-14 v1.6. Open the bounded native nested-default binding
  prerequisite at `1f538e33` with the existing Autonomous Mode roles.
- 2026-12-14 v1.7. Accept the native binding prerequisite and record
  exact gate evidence and the public expanded binding witness.
- 2026-12-14 v1.8. Record prerequisite release promotion and open the
  ordinary callable implementation with independent review.
- 2026-12-14 v1.9. Accept the bounded ordinary-callable projection and
  preserve exact canonical, cold and bundle verification.
- 2026-12-14 v1.10. Open the scoped async callable increment on the
  published ordinary task checkpoint.
