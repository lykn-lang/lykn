# Slice06 closing report — author-attested local candidate

2026-12-14. CC `/root/cdc_tail_try/tail_try_sol_cc`, requested approved
Sol6.1/high, Two-Contributor Workflow with independent CDC review.

**Current disposition: implementation proposed-done; slice acceptance pending.**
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
