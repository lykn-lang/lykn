# Slice06 closing report — author-attested local candidate

2026-12-14. CC `/root/cdc_tail_try/tail_try_sol_cc`, requested approved
Sol6.1/high, Two-Contributor Workflow with independent CDC review.

**Current CDC disposition: accepted local candidate c251364f; all3 TT rows done.**
See the final CDC reconciliation below. The original author disposition was
implementation proposed-done, with slice acceptance pending.
TT-01 is Operator-resolved. TT-02 and TT-03 remain open in the canonical ledger
until CDC independently verifies and reconciles them. This report supplies the
canonical CC close-set document; it does not close the slice or accept its author.

## Assignment, authority and source state

Implementation followed the preserved [original prompt](cc-prompt.md) and
[iteration02 handoff](cc-prompt-iteration02.md). This report alone is authorized
by [iteration03, record-only](cc-prompt-iteration03.md), recorded in planning
commit `dc6965af43ec619ae9d844805cfcc3dda9cd2451`. Required closing-slice and
row-closure guidance, the current slice plan/ledger, and the full proposed-done
report were read for this continuation. No source/build command or test was run
in this record-only continuation; its only write is this file. CDC owns source
and builds during independent verification and will commit planning.

Source home is the assigned Codex `worktrees/tail-try-contract/lang`, branch
`codex/tail-try-contract`, frozen baseline
`e4d431b7612c785ee624df5e69434d41926de7db`. The author handed off clean source
and no running build/test process at these exact local commits:

| Source commit | Author-delivered change |
| --- | --- |
| `4b73ed90226be81a0aaef40c9c08703f7090247f` | Native/public function-tail try values, bounded settled checked exits, embedded delivery inputs, Lykn regressions and guides/skill |
| `801524449018ee37297a84f78412ff5a372a5185` | Deferred input capability isolation, typed/discard/body-local cached-root replay and independent filtered-test output-parent setup; final handed-off HEAD |

Both commits used explicit paths with `git commit --only` and contiguous Codex
and Billo AI co-author trailers. The delivered state is a local task candidate.
It has not been integrated, pushed, published or accepted for release, and no
remote CI or GitHub mutation was performed. Source-correction count remains 0/5;
this Markdown continuation consumes no source-correction attempt.

Planning close-packet commit: **pending until CDC commits this report**.
The complete planning write list for this CC continuation is:

- `project08-maintenance/slice06-tail-try-contract/closing-report.md`

The first source commit's exact 16-path list, relative to the assigned source
root, is:

- `crates/lykn-lang/src/emitter/forms.rs`
- `crates/lykn-lang/src/semantic_roles.rs`
- `packages/lang/classifier.js`
- `packages/lang/expander-core.js`
- `packages/lang/deferred-function-body.js`
- `crates/lykn-lang/embedded/packages/lang/classifier.js`
- `crates/lykn-lang/embedded/packages/lang/expander-core.js`
- `crates/lykn-lang/embedded/packages/lang/deferred-function-body.js`
- `docs/guides/00-lykn-surface-forms.md`
- `docs/guides/03-error-handling.md`
- `docs/guides/05-type-discipline.md`
- `docs/guides/06-functions-closures.md`
- `skills/lykn/SKILL.md`
- `test/fixtures/tail-try-contract/runtime.lykn`
- `test/fixtures/tail-try-contract/macros.lykn`
- `test/forms/tail-try_test.lykn`

The second source commit touches only this 3-path subset:

- `packages/lang/expander-core.js`
- `crates/lykn-lang/embedded/packages/lang/expander-core.js`
- `test/forms/tail-try_test.lykn`

## Delivered behavior and scope preservation

The issue's exact `try-tail(39)` witness now returns 42 on native and public
routes. Selected try/catch final values participate only on semantic function
result-tail routes, including supported tail branches/groupings and macro output.
Native abrupt control supplies finalizer precedence. A normally completed source
finalizer restores its saved pending/value pair; abrupt cleanup replaces or
cancels it. Per-executable-region observers retain original declarations,
hoisting, lexical capture and TDZ, and check the surviving outgoing value once
after finalizers, return type before postcondition.

The public implementation delays wrapper selection through a private deferred
body specification at the existing expander seam. Macro occurrences expand once
in lexical order. Deferred prefixes/bodies are copied by occurrence with their
known private capabilities so final output passes cannot mutate reusable macro
input. Output is ordinary expanded kernel and survives JSON serialization and
compilation. Canonical and embedded compiler modules, browser paths and package
membership were exercised during implementation.

The [preserved proposed-done report](artifacts/cc-proposed-done.md#runtime-matrix-and-oracles)
contains the detailed runtime matrix and observations; this close report does
not duplicate it. The [execution record](artifacts/cc-execution.md) retains own
intake/readback, predecessors' attributed history, failed attempts, fixes and
source/runtime limitations. All authored test/helper/JSON/evidence logic was
Lykn; shell/CLI use was direct invocation and simple filesystem lifecycle.
No Python execution or parity exception was used.

General expression-valued try, unrelated P03 I4 work, a general phase/AST
migration, new dependencies, cache redesign and new generator semantics remain
outside the delivered scope. Existing ordinary checked functions and generator
policy were included in regression checks. The existing public non-tail binding
try route can emit invalid statement-only JavaScript; this issue did not repair
that separate boundary. Same-version warm embedded-cache readiness remains the
existing version/config/lock policy; current-payload proof used owned cold
caches and preserved global caches.

## Validation — CC attestation, not independent acceptance

All results below are retained implementation-phase observations on the named
candidate, not new checks performed during this record-only continuation.

| Check | Author-observed result |
| --- | --- |
| Final committed `make check`04 on `80152444` | exit 0; Rust 2,106 tests across 55 result groups, JavaScript/Lykn 1,736 tests with 80 steps, documentation 486 tests; all 0 failed |
| Source lint within final full gate | 236 files clean |
| Final focused `bin/lykn test test/forms/tail-try_test.lykn` | 4 passed, 0 failed, including native/public/JSON runtime, static NoValue/stripping, cached typed/discard root/raw AST replay and browser expansion |
| Isolated filtered later tests, with each output parent initially absent | `-- --filter 'static NoValue'` and `-- --filter 'private deferred root'`: each 1 passed, 0 failed, 3 filtered; original evidence preserved and restored |
| Committed `make check-cited-paths` | exit 0; 64 documents, 601 historical citations |
| `cargo package -p lykn-lang --list` | exit 0, empty stderr; new embedded private module and changed compiler modules included; no publication |
| Actual `bin/lykn build --browser` | exit 0; browser expander/compiler output independently executed 42 in focused test |
| Final cold materialized payload comparisons | classifier.js, expander-core.js and deferred-function-body.js each byte-equal to canonical source; all cmp exit 0 |
| Final handed-off source status / whitespace check | clean / `git diff --check` passed |

The browser build retains two upstream `astring` export-condition warnings.
Compiler unused-binding hints from specimen/helper compilation remain disclosed.
No gate, normalizer or expected result was weakened to obtain a pass. Browser
proof is actual bundle build plus compiler-facade runtime, not a live GUI witness.

Earlier observations remain separate: initial full gate01 stopped on an ordinary
cond emission regression, which was repaired in implementation; gates02/03
passed. Cached-root and typed-prefix replay failures led to the bounded private
lifecycle fixes. Rejected fixture syntax, macro numeric-AST construction and the
first incorrectly placed CLI filter option are retained as tooling/specimen
failures. Later regenerated replay files are AFTER proof, not frozen failure
bytes. See [checks and retained failures](artifacts/cc-proposed-done.md#checks-and-retained-failures)
and [final execution handoff](artifacts/cc-execution.md#final-committed-handoff--2026-12-14)
for exact provenance and exclusions. No duplicate standalone documentation suite
was run after the full gate.

## Ledger walk — all 3 opening rows accounted for

| Row | Canonical state / CC proposed disposition | Evidence and remaining gate |
| --- | --- | --- |
| TT-01 | done — previously resolved by Operator | [Attributed semantic decision](slice-plan.md#semantic-decision--2026-12-14): implicit tails with necessary bounded checked-exit support; CC does not independently authorize this policy |
| TT-02 | open / proposed-done, author-attested | [Native/public/JSON runtime matrix](artifacts/cc-proposed-done.md#runtime-matrix-and-oracles), focused and full gates; CDC must independently reproduce and review finalizer, target, scope, NoValue, type/post and async preservation |
| TT-03 | open / proposed-done, author-attested | Source/docs/skill/embedded/browser/package delivery and final gates above; CDC independent verification, row reconciliation and guide/book/P03 routing remain pending |

No row is silently dropped, converted to no-op, or deferred by CC. Proposed-done
is not a final ledger status. This report leaves canonical status changes and
acceptance to CDC's independent `cdc-verification.md` record. Autonomous closing
retrospective and programme reconciliation also remain CDC duties.

## Evidence and artifact inventory

The owning `artifacts/` directory contains these 2 durable supporting records:

- [cc-execution.md](artifacts/cc-execution.md): attributed intake, contract
  readback, before/after controls, failures/recovery, final gates and the
  [dated DD-50.6 amendment](artifacts/cc-execution.md#dated-dd-506-amendment-for-cdc-routing--2026-12-14).
- [cc-proposed-done.md](artifacts/cc-proposed-done.md): complete implementation
  handoff, per-TT proposal, runtime matrix, command results, limitations and
  source/build ownership transfer.

The assignment explicitly places generated/runtime evidence in ignored task
`target/` paths. At handoff, `target/tail-try-contract/` retains
`make-check01..04.log`, `fresh-artifacts*.log`, `browser-build*.log`,
`cargo-package-list*.log/.stderr`, `regression/` runtime outputs, saved source
controls, Lykn drivers and the Lykn-only totals helper. Browser bundles are
retained in its `browser-delivery/` directory after standard-tool generation.
Sibling `target/tail-try-isolated-static/` and `target/tail-try-isolated-root/`
retain the isolated filtered-test outputs. Ignored artifacts are local
reproduction evidence and have no publication claim; durable interpretation is
in the two preserved records above.

Source fixtures/tests and guides are delivered product files, listed in the
source inventory, rather than planning supporting artifacts. First-class slice
files—plan, ledger, initial and all 3 numbered prompts, and this closing report—
remain in the slice root and are excluded from the supporting-artifact count.
No historical prompt, predecessor finding or failed observation was erased.

## Bubble-up to the programme

This slice has no arc wrapper; it rolls directly into
[Project08 maintenance](../project-plan.md#delivery-verification-and-closure-contract).

1. **Assigned capability and delivered state.** Slice06 owns issue12's explicit
   tail-try return contract. The Operator-resolved choice has an implemented,
   documented and self-checked local native/public candidate at `80152444`, including
   its necessary bounded checked-exit support. Independent acceptance remains
   the next gate; integration, publication and release are distinct and unperformed.

2. **Findings for the parent plan.** Completion support had to preserve both
   pending marker and value per finalizer, original post/declaration scope, and
   once-expanded macro/body plans. Reusable compiler-owned macro inputs also
   require their private capabilities isolated from output finalization. These
   findings were addressed within the approved slice, not a new general I4 or
   cache programme. CDC should route the dated DD-50.6 amendment and the bounded
   P03 overlap, reconcile the parent issue12 roadmap's historical "policy decision
   required" wording against the recorded TT-01 decision and candidate, and record
   any resulting plan-body change with a dated version-history entry. CC makes
   no parent-plan change in this record-only continuation.

3. **Scope-as-specified versus scope-as-delivered.** The proposed local candidate
   includes native/public semantics, bounded checked-exit preservation, macro/JSON/
   replay paths, executable regressions, affected payload/delivery checks and
   guides/source skill. Independent source/runtime/full verification, TT-row
   reconciliation, programme closing retrospective and guide/book/P03 handoff are
   explicitly pending with CDC. Separate book work and human release gates are
   not claimed complete. General expression try and unrelated I4 work remain
   excluded; no new source scope or external action is inferred from this report.

The next-action owner is CDC: independently assess the candidate and this
per-row/bubble-up report, reconcile findings, and complete or explicitly retain
remaining gates. CC remains source-read-only after this report.

## Current correction01/5 — CDC-01, 2026-12-14

This appended current return supersedes the earlier80152444 implementation
handoff for pending acceptance, retaining its complete historical evidence above.
[Iteration04](cc-prompt-iteration04.md) authorizes only a shape guard in the new
native Return-tail try adapter and its real native CLI regression. CDC's
[independent review](cdc-verification.md#blocking-finding-cdc-01--new-tail-adapter-input-slice-can-panic)
reproduced the earlier positive gates but requested this repair; TT-02/TT-03
remain open. Formal source-correction count is now01/5.

New local source commit `ef8598bc6a8268d12beabdad6cb1359595aee1b6`, following
80152444 on `codex/tail-try-contract`, changes exactly:

- `crates/lykn-lang/src/emitter/forms.rs`
- `test/forms/tail-try_test.lykn`

The explicit --only commit retains both required co-author trailers. No other
source path changed. The adapter now records the existing source-span codegen
fatal before slicing an invalid catch body and returns inert lowering under the
recorded failure. Earlier checked first-fatal diagnostics and valid catch-binder
empty-body/NoValue policy are preserved. This is no whole-parser/legacy codegen
repair, new semantic choice or broader completion work.

Author red-before evidence separately reproduced both native exit101 panics;
the new targeted test failed101-versus1. After repair, both CLI probes exit1:
unchecked catch-binding diagnostic at1:30 and checked original statement-only
return diagnostic at1:1. Real CLI regression verifies no .js/.d.ts creation,
existing .js byte preservation on retry, no panic trace, typed valid-binder
NoValue rejection, and valid untyped empty-body output1/undefined. New-only test
1 passed0 failed4 filtered; whole tail-try5 passed0 failed; changed-test lint
clean and artifact refresh passed. Final full/citation repair receipt follows
when all required commands finish; no independent acceptance is claimed here.

The [current proposed-done correction](artifacts/cc-proposed-done.md#current-correction015--cdc-01-2026-12-14)
and [execution record](artifacts/cc-execution.md) retain detailed evidence.
Current raw logs/fixtures are under task `target/tail-try-contract/correction01/`,
plus correction01-before.log; all previous artifacts remain in their existing
homes. No new durable supporting-artifact file is introduced. CC does not edit
plans, ledger or reviewer record, and CDC commits planning.

Programme bubble-up remains bounded: CDC-01 closes a newly added unsafe input
slice rather than treating an existing legacy top-level panic as permission for
new unsafe lowering. That legacy residual stays separately disclosed. TT-01
policy is unchanged; TT-02/TT-03 require independent verification on the repaired
commit. Guide/book/P03 routing, programme retrospective, integration and human
release gates remain with their existing owners; no external action follows.

### Correction01 final gate and handoff

Author attestation on final repair
`ef8598bc6a8268d12beabdad6cb1359595aee1b6`: committed full `make check`
exited 0, with **2,106 Rust tests** across 55 result groups, **1,737 JS/Lykn
tests** with 80 steps, and **486 documentation tests**, all 0 failed. Source
lint was clean across 236 files. Committed `make check-cited-paths` exited 0
(64 documents, 601 historical citations). New-focused result is 1 passed,
0 failed, 4 filtered; whole tail-try result is 5 passed, 0 failed. Existing
unused-binding hints remain disclosed. No duplicate standalone docs suite ran.
Raw logs and red-before/green-after command outputs remain in the correction
inventory above, interpreted in the two existing durable supporting records.

Final source status was clean and all processes had finished at handoff. CC
returns source/index/build ownership to CDC and remains source-read-only.
Correction01/5 is proposed-done pending independent review; TT-01 remains
Operator-resolved and TT-02/TT-03 remain open for CDC's repair verification,
ledger reconciliation and programme routing. This scoped repair introduces no
additional integration, external-action or release authority.

## Current correction02/5 return — 2026-12-14

Current source is `c251364f653a5336eaa79a1735fba5e92e4ba8d3`, following logical
adapter repair `43fd058815a0ae5a4464f2e43b9c756080ff605f` and correction01 baseline
ef8598bc. Both authorized explicit-path local commits retain the mandatory
trailers. [Iteration05](cc-prompt-iteration05.md) is the current directive;
formal source-correction count is **02/5**. Earlier reports/evidence remain
historical, without silently carrying an old source pin into this return.

Only the last logical operand inherits Return use. Native/public admission and
NoValue reachability now agree with existing adapters, terminal return and
whitelisted kernel result wrappers. One compact conformance census is complete.
Selected match 42/43 with exact cleanup/post trace discriminates its result tail,
and the actual browser expander executes a logical tail. Earlier operands,
Assign/call arguments and general expression try remain outside the feature.
The [current proposed-done packet](artifacts/cc-proposed-done.md#current-correction025--logical-result-tails-2026-12-14)
contains the exact eight-path inventory and bounded new matrix; the preserved
full implementation matrix is not duplicated here. The
[execution receipt](artifacts/cc-execution.md#final-correction025-gates-and-author-handoff--2026-12-14)
retains raw inventory, before/after observations, finite census and qualifications.

Author-attested final full `make check` exits 0: Rust **2,106 / 55 groups**,
JS/Lykn **1,738 / 80 steps**, docs **486**, all 0 failed; lint **236 clean**.
Focused suite **6/6**, committed citations **64 documents / 601 historical
citations**, browser build and crate input list pass. Exact retained logical
source independently executes 42 through native/public/JSON. New owned cache's
three actual materialized modules each compare equal to canonical source;
cold native macro behavior passes. Two upstream browser warnings, compiler
hints, previous failures, legacy top-level catch and unknown warm-cache
applicability remain disclosed. No source change followed the final gate.

Per-row disposition stays author-proposed: TT-01 Operator-resolved;
TT-02/TT-03 await CDC's independent correction02 verification, acceptance and
ledger reconciliation. Programme bubble-up is a bounded result-role conformance
repair, with no general expression try or unrelated P03 I4 expansion. Guide/book/
programme routing and integration/release authority remain with their existing
owners. This report does not upgrade author evidence to independent acceptance.

Final source is clean, all commands finished, and source/index/build ownership
returns to CDC. CC remains source-read-only. Only the three authorized CC report
artifacts were appended; no plan/ledger/reviewer edit or planning commit was made.

## Final CDC reconciliation — 2026-12-14

This section is authored by CDC `/root/cdc_tail_try`, not an upgrade of CC's
self-attestation. The [independent verification](cdc-verification.md#correction02-final-independent-acceptance--2026-12-14)
accepts clean local c251364f653a5336eaa79a1735fba5e92e4ba8d3 after formal
correction02/5. All3 opening ledger rows are done, none deferred/no-op or dropped:
TT-01 is the attributed Operator decision; TT-02 has independently reproduced
native/public/JSON semantics and settled contract/transfer controls; TT-03 has
independent source/docs/skill/payload/full/delivery checks and actual routing.

CDC's own focused6/6 and full make check passed Rust2106/55 groups,
JS/Lykn1738/80 steps, docs486, all0 failed; lint236 clean. Own committed
citations, browser build, crate input list and3 cold materialized byte comparisons
passed. Exact preserved logical failure now compiles/executes42 on Deno2.9.6.
Earlier failures, warnings, source pins and applicability remain in this report
and the reviewer record. Source is clean; all processes finished.

The final supporting-artifact inventory is exactly3 files: existing
cc-execution.md and cc-proposed-done.md, plus CDC's
[guide/book/P03 handoff](artifacts/guide-book-handoff.md). Initial prompt and all
5 numbered prompts are preserved in the slice root, alongside canonical
plan/ledger/close-set and [CDC retrospective](cdc-retrospective.md); these are
first-class records, not supporting-artifact count. CC raw evidence stays in
its recorded ignored target homes. CDC raw final evidence/bundle copies are in
task target/cdc-tail-try-review/correction02/ with a separate owned cold cache.

Programme bubble-up is complete in its actual body/version history: #12 now
points to the independently accepted LOCAL capability rather than an unselected
semantic decision. It retains the real P03/P02 book recipient/human gates and
the two existing try-boundary residuals with re-entry triggers. Broader I4,
ordinary expression try, warm-cache policy and new generator semantics were not
silently incorporated. No new arc/slice dependency is needed for this local
outcome. Integration, push, remote CI, publication, GitHub closure and separate
book/release acceptance were not performed or authorized by this close.
