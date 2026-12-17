# Typed guard and boundary prerequisites ledger

2026-12-17. The [bounded S11 handoff](closing-report.md) closes at
compiler `04e89752` on release `2f15f7cb` and Book `1161cce6`.
[D31](cc-prompt-iteration31.md) reran the composition after D29 joined
the release. Published planning separately records the
[D27/D29 release verification](https://github.com/lykn-lang/lykn/blob/ad252ae115e2df56226f1815cf7f226bab6786dc/project03-language-evolution/arc04-qualified-adts/slice10-typed-boundary-prerequisites/artifacts/release-selected-typed-iterator-discard-promotion.md).
The following entries retain the earlier delivery history. The status
table records the final disposition.

[Delivery 28](cc-prompt-iteration28.md) opens the two-selection geometry
for named synchronous generators and the paired Book §21.3 example.
Acceptance requires replay of the [frozen witness](artifacts/two-selections-one-iterator-baseline.lykn)
and the route and preservation checks in the delivery contract.

The [D28 delivery](artifacts/two-selections-one-iterator-delivery.md)
verifies the bounded two-selection lane and paired Book lesson locally.
TB-02, TB-04 and TB-05 retain their open status.
The [D28 paired rebase verification](artifacts/two-selections-one-iterator-rebase.md)
accepts compiler `96ab9222` and Book `422d91ea` on their rebased
task branches, including actual D27/D29 preservation and Book
execution, tooling and render checks.

The [parallel D19 mechanism proof](artifacts/generator-live-binding-proof.md)
independently accepted the fixed named synchronous witness on release
`c12e0da7` with the `a1145d81` writers. Its exact inputs, correction and
output remain with that evidence. The mechanism proof covers the tested live
leaf binding and call-time body-var seed. The published generator delivery
and remaining TB-02 obligations are recorded below.

The [published-release replay](artifacts/release-generator-live-binding-replay.md)
matches the fixed mechanism and binding oracles on both emitters at `b131ac88`.

Opened 2026-12-14 from published release `7a5db687`.
[Plan](slice-plan.md) · [Initial CC prompt](cc-prompt.md)

Resumed 2026-12-15 on the independently checked D08 composition `70db112d`.
The [local D09 evidence brief](cc-prompt-iteration09-paused-evidence.md) and
D10 remain paused history. The corrected
[representative inventory](artifacts/formal-inventory-acceptance.md) is accepted.
[Delivery 15](cc-prompt-iteration15.md) has no accepted production design.
D16's native callback primitive is independently accepted. The
[checkpoint](artifacts/evidence-phase-checkpoint.md) records the remaining
generator and iterator design work.
The [early D14 Book leg](artifacts/book-lessons-acceptance.md) is accepted
against source `70db112d`, with final source re-pin still required. The
[resumption receipt](artifacts/resumption-2026-12-15.md) retains exact pins and
preservation. No additional row is closed.

The [void increment](artifacts/void-admission-acceptance.md) is independently
accepted locally at source `4b951146` and Book `7f1def67`, following Duncan's
explicit decision. Canonical validation, actual admission and preserved-return
checks, cold embedded compilation and paired Book evidence pass. TB-03 is done.
The [promotion receipt](artifacts/release-void-promotion.md) verifies the released
compiler at `c12e0da7` and paired Book pages at `28d1e050`.

The [checked generator checkpoint](artifacts/generator-formal-delivery.md)
is independently accepted at `a1145d81` over `c12e0da7`. It
covers supported object formals while keeping the distinct historical
evidence assignments. Delivery 09 left generator defaults, source rest,
formal/body conflicts and iterator-crossing typed formal setup open.

The [release promotion](artifacts/release-generator-formals-promotion.md)
published `a1145d81` after release-local validation and records
the subsequent hosted cold-cache failure in its kernel-writer test.
[The test-only repair](artifacts/release-generator-cold-ci-repair.md)
is published at `6f1376ba` with all six hosted jobs green.
[Delivery 19](cc-prompt-iteration19.md) opens the bounded generator
default and live parameter work on the new task branch.
Its [independent verification](artifacts/generator-live-defaults-delivery.md)
accepts `8c687e54` for the supported live-default route. TB-02 remains
open for generator source rest and discard staging, owned
redeclarations, typed iterator crossing and unproved target roles.
Delivery 19 also recorded a native default value-lowering gap.
The [live-default release promotion](artifacts/release-live-defaults-promotion.md)
published `8c687e54` with all six hosted jobs green.
[Delivery 20](cc-prompt-iteration20.md) opens repair of the shared
native default value-lowering gap from that release.
Its [independent verification](artifacts/native-default-value-lowering.md)
accepts the repair at `c04a4660` on the published task branch. The
original reported nested-default case and the shared ordinary
preparation paths now use native value lowering.
The [release promotion](artifacts/release-native-defaults-promotion.md)
published `c04a4660` with all six hosted jobs green.
[Delivery 21](cc-prompt-iteration21.md) opens generator rest support
from that release.
[Delivery 21 verification](artifacts/generator-rest-delivery.md)
accepts `3243dd68` on the published task branch for named trailing
rest and nested array rest with intact iteration. TB-02 remains open
for generator discard staging, owned formal/body overlaps, typed
projection through iteration and unproved binding roles.
The [release promotion](artifacts/release-generator-rest-promotion.md)
published `3243dd68` with all six hosted jobs green.
[Delivery 22](cc-prompt-iteration22.md) opens generator discard staging
on that baseline.
[Delivery 22 verification](artifacts/generator-discard-delivery.md)
accepts `94d40c3b` on the published task branch. Its checked scalar,
object, array and rest discard oracles pass. Owned formal/body
redeclarations, typed traversal through iterators, and unproved
binding roles remain open under TB-02.
The [discard release promotion](artifacts/release-generator-discard-promotion.md)
published `94d40c3b` with all six hosted jobs green.
[Delivery 23](cc-prompt-iteration23.md) opens generator body redeclarations
with call-time copies of the initialized formal values.
[Delivery 23 verification](artifacts/generator-body-hoist-delivery.md)
accepts `b131ac88` on the published task branch for direct scalar
body vars, unique direct function winners and their composition.
Overlapping destructured, loop-header, non-direct and duplicate sites,
typed traversal through iterators and unproved binding roles remain
open under TB-02.
The [body-redeclaration release promotion](artifacts/release-generator-body-hoist-promotion.md)
published `b131ac88` with all six hosted jobs green.
[Delivery 24](cc-prompt-iteration24.md) opens one bounded typed
iterator crossing in a generator formal.
[Delivery 24 verification](artifacts/generator-iterator-projection-delivery.md)
accepts `42149063` on the published task branch. The real array
assignment preserves call-time advancement, getter order and
closing, and the first-resume guard receives the same selected
object. Wider generator and ordinary iterator projections remain
open under TB-02.
The [generator iterator release promotion](artifacts/release-generator-iterator-promotion.md)
published `42149063` with all six hosted jobs green.
[Delivery 25](cc-prompt-iteration25.md) opens the same bounded geometry
for ordinary single-clause callables.
[Delivery 25 verification](artifacts/ordinary-iterator-projection-delivery.md)
accepts `67f0e90d` on the published task branch for bounded named
and anonymous ordinary callables, including their async forms.
Wider crossed signatures, typed discards and body overlaps on the
new path, and multi-clause iterator projection remain under TB-02.
The [ordinary iterator release promotion](artifacts/release-ordinary-iterator-promotion.md)
published `67f0e90d` with all six hosted jobs green.

[Delivery 26](cc-prompt-iteration26.md) addresses bounded iterator
projection in the selected clause from published `67f0e90d`.
[Delivery 26 verification](artifacts/multi-clause-iterator-projection-delivery.md)
accepts `d7ab04f4` on the published task branch, including competing
dispatch and selected binding immutability. Wider geometry and
unproved binding roles remain open under TB-02.
The [selected-clause release promotion](artifacts/release-multi-clause-iterator-promotion.md)
published `d7ab04f4` with all six hosted jobs green.

[Delivery 27](cc-prompt-iteration27.md) opens the fixed positional
typed discard inside the ordinary iterator projection from
published release `d7ab04f4`.
[Delivery 27 verification](artifacts/ordinary-typed-iterator-discard-delivery.md)
accepts `c47022a7` on the published task branch. Generator and
selected-clause discard composition and wider iterator shapes
remain open under TB-02.

The [independent D27 rebase](artifacts/ordinary-typed-iterator-discard-rebase.md)
accepts `5c53f3f7` on published release `c1b83f64`.
[Delivery 29](cc-prompt-iteration29.md) continues the bounded
typed-discard case in the winning multi-clause arm.
[Delivery 29 verification](artifacts/selected-typed-iterator-discard-delivery.md)
accepts `2f15f7cb` on the published task branch. Wider geometry and
typed-discard composition in the generator iterator lane remain open
under TB-02.
The [D27/D29 release promotion](artifacts/release-selected-typed-iterator-discard-promotion.md)
published `2f15f7cb` with all six hosted jobs green. The
[D28 rebase](artifacts/d28-rebase-assignment.md) follows on the
compiler and Book task branches.

| ID | Criterion | Verification | Status |
| --- | --- | --- | --- |
| TB-01 | The existing `:symbol`, `:bigint` and `:promise` builtin guards agree in native and public Source. | [Independent predicate verification](cdc-verification.md#initial-assignment--builtin-runtime-predicates) reproduces actual guards, host hygiene and native stripping at `683a1cc4`. The [final composition](artifacts/d27-d28-composition.md) passes the materialized builtin population. The separate overload-selection baseline remains recorded. | done |
| TB-02 | An admitted nested annotation tests the selected value and preserves observable order. | [Delivery 01](cdc-verification.md#delivery-01--selected-clause-body-object-projection) is [published](artifacts/release-s10-promotion.md) at `62120687`. [Delivery 02](artifacts/formal-parameter-proof.md) proves scope and generator staging. [Delivery 03](artifacts/nested-default-binding-prerequisite.md) published the native prerequisite at `e4d431b7`. [Deliveries 04 and 05](artifacts/release-formal-projection.md) published ordinary and bounded async projection at `5edc13c3`. [Delivery 06](artifacts/release-async-hoist-promotion.md) published scalar statement vars and unique direct functions at `14ead3cd`. [Delivery 07](artifacts/async-destructured-loop-vars-delivery.md) is [published](artifacts/release-pattern-vars-promotion.md) at `308a161e` for destructured and immediate C-style loop-header vars. [Delivery 08](artifacts/release-catch-functions-promotion.md) published simple catch-name overlaps and duplicate direct functions at `a9fe9cf0`, with the seeded-var name-collision hold. [Delivery 09](artifacts/release-generator-formals-promotion.md) published bounded checked generator formals. [Delivery 19](artifacts/generator-live-defaults-delivery.md) accepts default evaluation and exact live bindings on the task branch, with the remaining cases recorded above. [Delivery 21](artifacts/generator-rest-delivery.md) accepts bounded generator rest at `3243dd68`. [Delivery 22](artifacts/generator-discard-delivery.md) accepts generator discard staging at `94d40c3b`. [Delivery 23](artifacts/generator-body-hoist-delivery.md) accepts direct body-var and function redeclarations at `b131ac88`. [Delivery 24](artifacts/generator-iterator-projection-delivery.md) accepts one bounded generator iterator crossing at `42149063`. [Delivery 25](artifacts/ordinary-iterator-projection-delivery.md) accepts the same bounded ordinary callable crossing at `67f0e90d`. The [final D27–D29 composition](artifacts/d27-d28-composition.md) accepts the three exact new shapes. The [handoff](closing-report.md#deferred-tb-02-work) gives the remaining cases an Arc04 owner and re-entry condition. | deferred |
| TB-03 | Existing `:void` positions and checked versus stripped behavior have explicit, tested dispositions. | [Independent void acceptance](artifacts/void-admission-acceptance.md) verifies contextual rejection before stripping, diagnostic ownership, preserved explicit returns and the native/public/browser/embedded routes. [Promotion](artifacts/release-void-promotion.md) verified compiler `c12e0da7` and Book `28d1e050`. | done |
| TB-04 | Native, public, browser and embedded boundary behavior composes and the user guidance matches it. | [Exact D27–D29 composition](artifacts/d27-d28-composition.md) passes the canonical suite, real executable routes and paired Book. Accepted for the measured boundary shapes. | done |
| TB-05 | S10 hands off the verified boundary prerequisites to S11 without reducing wider obligations. | [Closing report](closing-report.md), [retrospective](cdc-retrospective.md) and explicit carry-forward of the original LC-04/05, S11–S13 and Arc06 obligations. | done |
