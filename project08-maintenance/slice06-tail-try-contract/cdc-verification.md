# CDC independent verification — integrated, CI green, issue closed, planning published

Reviewer `/root/cdc_tail_try`, separate from Sol CC, 2026-12-14. Reviewed source
801524449018ee37297a84f78412ff5a372a5185 against frozen e4d431b7; source clean.
Current semantic contract is the original prompt plus approved iteration02;
iteration03 only authorized CC's canonical report. No source repair by CDC.

## Reproduced positive evidence on80152444

- Read all canonical compiler deltas, private lifecycle module, source guide
  deltas, tracked runtime/macro fixtures and Lykn regression tests; compared
  source boundary/diagnostic/native/public consumers. Remaining mirror/complete
  delivery review will finish on the repaired candidate.
- Actual Deno2.9.6 and task binary; independent focused suite4 passed0 failed
  in a NEW owned XDG embedded cache. Log/source outputs under task
  target/cdc-tail-try-review/. All3 actual cold-materialized compiler files
  cmp0 against canonical classifier, expander and deferred-body module.
- Independent `make check` exit0 on80152444, all native/public/Lykn/docs gates;
  raw log target/cdc-tail-try-review/make-check.log ends All checks passed.
  This is reproduced evidence for that revision, not future repaired source.

## Blocking finding CDC-01 — new tail adapter input slice can panic

Actual local fixtures, stdout/stderr preserved under owned CDC target prefix:

```lykn
(func malformed :body (try 1 (catch)))
(func malformed :returns :number :body (try 1 (catch)))
```

Each separately passed to actual bin/lykn compile exits101 and panics at new
emitter/forms.rs2698 (`range start index 2 out of range for slice of length1`).
The new catch-tail branch slices parts[2..] without validating a binder slot.
The checked route can already have recorded a normal statement-only diagnostic,
but the subsequent lowering panic bypasses its checked failure boundary.
Rust no-input-driven-panic guidance and the prompt's existing diagnostic
obligations require a narrow guard before that new slice. Do not merely replace
it with an empty body and let invalid syntax silently through.

The unchanged top-level `(try 1 (catch))` also exits101, at legacy codegen
emit.rs1125 (`range start index1 out of range for slice of length0`). Codegen
and runtime-name files are unchanged from baseline. This is a separate existing
malformed-catch residual; it does NOT establish that checked-tail preservation
is adequate or excuse unsafe newly added code. CDC initially considered the
shared panic class sufficient for deferral; root correctly required the scoped
new-adapter repair. No broad parser rewrite or #8 reopening follows.

## Disposition and next verification

TT-01 remains Operator-resolved. TT-02/TT-03 stay open. First FORMAL source
correction01/5 is issued as cc-prompt-iteration04.md; previous0/5 initial
self-check/transport history is retained. CC owns the repair after explicit
handoff; CDC will independently reproduce checked+unchecked normal diagnostic,
nonpanic/no-artifact behavior, valid empty-body control, focused suite and final
required gate on the new commit. Prior green evidence is historical applicability
context only; it is not silently upgraded across the repair.

## Correction01 independently resolved on ef8598bc — 2026-12-14

Read the four-line guard and CLI regression delta. Both formerly panicking
inputs now independently exit1: catch-binding error / original checked
statement-only error, no unwind. Own focused5/5 reproduces real output
noncreation/preservation and valid empty-body controls. Own make check exit0:
55 Rust result groups, JS/Lykn1737 tests80 steps, docs486, all passing. Actual
browser build0 and cargo package-list0/empty stderr reproduced; all3 embedded
modules present. CDC-01 resolved; legacy top-level residual remains separate.

## Blocking CDC-02 — last logical operand loses result-tail role

Actual source at ef8598bc (owned target logical-tail.lykn):

```lykn
(func logical-tail :returns :number :body (or false (try 42 (finally 99))))
(console:log (logical-tail))
```

Native compile exits0, but result initializer is `false || try { ... }`;
Deno2.9.6 exits1 with SyntaxError Expression expected. This is a valid last
operand result-tail composition, distinct from an earlier value-tested operand.
Existing direct-logical Return adapters provide needed control flow, but tail
admission/normal summaries omit it. Root confirms the repair is within scope.
Verdict stays changes requested; correction02/5 is cc-prompt-iteration05.md.
Earlier green evidence retains actual source pins, not automatic acceptance of
the repair. A compact existing-adapter/admission/NoValue census follows the
bounded logical fix before final gates, not an open-ended investigation.

## Correction02 final independent acceptance — 2026-12-14

CDC independently accepts clean local task HEAD
`c251364f653a5336eaa79a1735fba5e92e4ba8d3` on `codex/tail-try-contract`, from
frozen e4d431b7, under [iteration05](cc-prompt-iteration05.md). Correction count
ends02/5. Source/index/build ownership returned after all CC processes finished;
CDC checked actual identity/clean status before and after its own commands.
Earlier review findings and their actual source-qualified evidence remain above.

Read the complete immutable43fd0588 native/public compiler and test delta and
the complete c251364f test-only follow-up. Last logical operand alone inherits
Return; earlier tested operands and outer Assign retain prior roles. Admission,
literal short-circuit/abrupt-prefix summaries and terminal/whitelisted kernel
result wrappers agree with existing dispatch. No generic recursive scan or
transport function was added. The finite [census](artifacts/cc-execution.md#correction02-finite-existing-return-dispatchadmission-census)
is source-grounded; selected match42/43, cleanup-before-post and NoValue controls
now discriminate its previously source-only row. The earlier full compiler,
guide/skill, scope/TDZ, finalizer cancellation and reusable-root review remains
applicable; the final whole focused/full runs reproduce affected behavior.

Own evidence under task `target/cdc-tail-try-review/correction02/`:

| Independent check | Actual result |
| --- | --- |
| Focused whole tail suite in NEW owned `cache-correction02` | exit0;6 passed0 failed, native/public/JSON, macro once/order/replay, browser expander, NoValue/strip, catch CLI artifact preservation and expression exclusions |
| Final `make check` | exit0; Rust2106 across55 result groups, JS/Lykn1738 with80 steps, docs486, all0 failed; lint236 clean |
| Same saved logical failure bytes | native compile0; Deno2.9.6 runtime0/output42, separate stdout/stderr; previous false-success bytes remain intact |
| Committed citation gate | exit0;64 documents,601 historical citations |
| Actual browser build | exit0; both standard bundles copied into owned target;2 unchanged upstream astring export-condition warnings retained |
| `cargo package -p lykn-lang --list` | exit0;empty stderr; classifier/expander/deferred-body embedded inputs present; no publication |
| Actual cold materialized payload | all3 modules separately cmp0 against canonical source; no global cache deletion |
| Final source identity / whitespace | clean c251364f;`git diff --check`0;no process remains |

Exact totals were independently computed from the own full log using the
inspected existing Lykn-only summarizer, compiled into owned review output.
No duplicate standalone docs suite ran. Browser evidence is actual bundle build
plus compiler-facade runtime, not a live GUI witness. Existing compiler specimen
unused-binding hints and browser warnings remain disclosed.

CDC briefly templated three cmp command strings in JavaScript tool orchestration,
contrary to the command-construction policy; this authored no helper file or
product code. It was disclosed and replaced by three explicit literal native
calls, each0. No Python execution occurred. This tooling deviation is retained
separately from source correction counts and does not upgrade old evidence.

### Final row walk and programme bubble-up

All3 opening rows remain accounted for; none is silently deferred or dropped.

| Row | Final status | Accepted basis |
| --- | --- | --- |
| TT-01 | done | Duncan's attributed implicit-tail decision with bounded checked-exit support and root's Lykn/JS clarification |
| TT-02 | done | Own source review and native/public/JSON runtime oracles: selected branches, settled finalizers/cancellation, original transfers/identity, type-before-post once, lexical/TDZ, supported async/awaited-post and unchanged generator limits; latest logical/match controls above |
| TT-03 | done | Independently verified local source/docs/skill/payload/delivery/full gates; canonical CC report reconciled, guide/book/P03 handoff routed through actual programme recipients |

The slice delivered its assigned #12 capability at the authorized LOCAL candidate
endpoint, with no general expression try or wider P03 I4 takeover. Ordinary
function regressions, snapshots and normalizers stayed intact. All issued prompts
remain in place (initial plus iterations01–05); CC closing-report/current return
matches iteration05. The actual supporting-artifact inventory is exactly3 files:
cc-execution.md, cc-proposed-done.md and guide-book-handoff.md. Canonical close-set,
plan/ledger, six prompts and cdc-retrospective.md remain first-class slice files.
Ignored task target evidence is local reproduction material, not published data.

This direct-to-project slice has no arc wrapper. Programme body/version history
now records approved semantics and accepted local candidate rather than the
stale unselected-policy row. It owns the [handoff](artifacts/guide-book-handoff.md)
until real P03/P02 recipients consume it, plus existing legacy top-level catch
and public non-tail expression diagnostic residuals with re-entry triggers.
No new programme slice or broader structural dependency is needed for #12.
Book fence/render/HTML/EPUB/human gates, wider I4 and same-version warm-cache
policy remain separately owned; none is claimed resolved here. No integration,
push, remote CI, publication or GitHub mutation occurred or is authorized by
this acceptance. [Retrospective](cdc-retrospective.md) records CDC's own readiness
and review errors as well as successful controls.

## Release integration continuation — 2026-12-14

Duncan's explicit expanded authority is recorded in the current plan and
[iteration06](cc-prompt-iteration06.md). The earlier c251364f local acceptance
remains source-qualified; it is not evidence for a changed release composition.
TT-04/05 remain open until integrated checks, exact CI and actual closure/push.

CDC fetched and independently verified clean task c251364f and clean local/remote
release14ead3cda3248eda28a55c5006c225785b9f99c3, with12 target-only/5 task-only
commits. Created recovery branch codex/tail-try-contract-pre-integration-c251364f
at the original accepted HEAD, then started the authorized rebase. It stopped1/5
on canonical/embedded expander-core import conflicts only. CC received stable
sole source/index/build ownership; no process or competing writer remained.

Rebase completed at7e3f3007366e12ac51ceff10ad1e930138580a33. CDC's own range-diff
shows commits2–5 patch-identical; commit1 retains new target ordinaryTracking
context and combines compileLetPattern/stageOrdinaryFormals imports, preserving
the target's staging calls. Exact old→new mapping:

| Original | Rebased |
| --- | --- |
| 4b73ed90226be81a0aaef40c9c08703f7090247f | 72b73700ed6383d79e51c94b69b3b9edec74d5cf |
| 801524449018ee37297a84f78412ff5a372a5185 | c4ba9d04b5731174a8fb98d95a87d23f2d85f9fe |
| ef8598bc6a8268d12beabdad6cb1359595aee1b6 | 6596d1223a66716a261cb60f7c451a2e521198dc |
| 43fd058815a0ae5a4464f2e43b9c756080ff605f | 181f85243e9b447ab02795f40b3360c4b9866021 |
| c251364f653a5336eaa79a1735fba5e92e4ba8d3 | 7e3f3007366e12ac51ceff10ad1e930138580a33 |

Source-grounded preparation identified two composition obligations before code:
native named-func tail-try early return bypassed the target's final formal
staging hook, and public deferred occurrence cloning omitted its new coupled
selector capability. CC's red measurement on the pure rebase confirms both
routes fail the selected-parent guard discriminator; those red runtime claims
remain author-attested, with frozen emitted JS/errors in owned task target.

CDC read complete immutable c98039593b0a79150b7ca9344d06abdb67a453de seven-path
delta. Native uses common final assembly and the existing staging hook; the
whitespace-insensitive diff confirms ordinary branch logic is otherwise retained.
Public copies the known selector marks with per-occurrence descriptor mapping;
no printed-name or public-AST carrier is introduced. Complete test delta covers
selected-parent guards against a valid same-named outer alias, ordered defaults,
body-var/default-closure separation, fn, async hoist and awaited post, browser
runtime and cached marked-root/raw AST/JSON replay. No new source finding at
this read. Final runtime/build evidence is still required.

First composition full gate failed at lint because3 intentional raw body-var
shadows are gate-failing warnings. CC's earlier lint0 claim is retracted: a
combined lint+diff display exposed only the later command's status. The failed
full/lint observations are preserved. Bounded test-only follow-up
bf50843463aa7cf049d546be2ffde284f8ce8c1e uses the established release body-var
macro for the same3 declarations. CDC read its complete diff. CC separately
reports whole native JS cmp0 and a Lykn-only entire-public-JS equality check
between frozen raw and macro variants under the SAME repaired compiler; actual
positions and all behavioral oracles are retained, no scanner/rule/selection or
expectation weakening. Standalone lint0 and focused7/7 are author-attested.
The pure-rebase binary was not separately retained, so optional macro-variant
red replay is unclaimed. Final full gate on bf508434 is in progress; no release
integration, push or upgraded acceptance follows from this interim record.

The next author full attempt stopped at optional evidence setup: the existing
macro_dependencies.rs helper requires its supplied absolute evidence directory
to exist before tests start. CC omitted precreation;14 setup assertions failed
before M6/product execution. Source bf508434 stayed unchanged, failed log retained,
owned directory created and a fresh-cache full rerun issued. CDC's earlier
validation hint also omitted this precondition; this is an author-readiness/setup
error, not evidence of14 semantic regressions or a source-correction reset.

Final iteration06 author gate passed on bf508434. After stable handoff CDC
independently reproduced focused7/7 in a NEW cache, inspected the Lykn-only
spelling validator and separately compared entire native/public raw-var versus
macro-var programs, each cmp0. Actual source was clean. Before fast-forward,
CDC fetched/rechecked: BOTH local and remote release now308a161e, so no stale
integration/push was attempted. Preserve bf recovery and continue under
iteration07; these successful14ead-composition receipts do not silently prove
the newly advanced target. Standard source-correction count stays02/5.

Iteration07 returned clean8f04d5276434de6ac61282ad630032b995be5243. CDC's own
range-diff confirms all7 prior task patches equivalent after the clean308a
rebase; read the complete27-line test-only follow-up. It exercises whole-pattern
body assignment and destructured C-style var header INSIDE the terminal try,
default parameter7 versus body19, shared callbacks/final loop binding2, return42
and cleanup-before-post. No product change was required for the new target.
After stable source ownership handoff CDC independently reproduced focused7/7
with a NEW cache-refresh308 (old same-version cache was not reused as proof).

Immediate pre-fast-forward fetch again showed clean local/remote308a unchanged.
CDC's actual `git merge --ff-only 8f04d5276434de6ac61282ad630032b995be5243`
succeeded in the assigned release/0.6.x home, without a merge commit. Independent
full make check is now running THERE with a NEW owned cache and precreated
absolute standard M6 directory under target/tail-try-integrated-review/. No push,
CI acceptance or issue closure is claimed until the remaining gates complete.

## Integrated release and exact CI accepted — 2026-12-14

CDC independently accepts release/0.6.x at
`8f04d5276434de6ac61282ad630032b995be5243`, fast-forwarded from actual target
`308a161ee6da19bbed00327af93c7df581c63aff`. The two earlier recovery refs retain
c251364f and bf508434. No merge commit, force push or foreign source rollback.
Formal source corrections end at02/5; integration self-check/setup failures
above remain separately preserved, not erased or used to reset the allowance.

The following are CDC-reproduced results in the ACTUAL release home, not a
promotion of CC's task-only attestation. Raw evidence is under
`target/tail-try-integrated-review/`; totals use the inspected Lykn summarizer.

| Independent integrated check | Actual result |
| --- | --- |
| Canonical `make check` | exit0; Rust2,132 across58 groups, JS/Lykn1,748 with89 steps, docs486; all0 failed; lint239 clean; docs retain15 skipped blocks |
| Bundle hard gate | exit0;72,755 gzip bytes <81,920, same-tool baseline comparison; upstream astring warnings retained |
| Actual cold-materialized tail suite | exit0;7/7 using Lykn-generated import map to the NEW owned cache, exercising native/public/JSON/browser and selector/root replay composition |
| Standard cold M6 |20 canonical/embedded/materialized comparisons and all5 public populations successful; actual status receipts separately read |
| Affected payload | classifier, expander, surface-helpers, binding-projection and deferred-body each separately cmp0 to actual owned materialization AND tracked mirror |
| Exact retained spelling inputs | immutable c980 raw and bf508 macro each compiled0 on CURRENT release compiler; entire native programs cmp0; reused Lykn public equality oracle0 and separate public cmp0 |
| Browser, package and citations | actual browser build0; package-list0/empty stderr includes all5 affected inputs; committed citations0 (64 documents/601 historical) |
| Source state | clean exact8f04 before/after gates; whitespace gate0; no source change during validation |

The additional cold route reuses the existing seven-test population, not new
semantic probes. Its small import-map generator and the path-adapted existing
spelling validator are Lykn; native tools only execute direct commands. The
same-version global warm-cache policy remains unchanged and was not cleared.
Browser evidence remains actual build plus compiler-facade runtime, not live GUI.

CDC fetched/rechecked remote308a after all local gates, then normally pushed the
VALIDATED IMMUTABLE8f04 SHA to refs/heads/release/0.6.x. Actual ls-remote matched.
[CI run49461314485](https://github.com/lykn-lang/lykn/actions/runs/49461314485)
has event=push, exact head8f04, status=completed, conclusion=success. Watch exited0
and live job view confirms ALL SIX jobs passed:

| Job | GitHub job ID | Conclusion |
| --- | --- | --- |
| Lint |152258795607|success|
| Rust + JS + lykn tests |152258795422|success|
| Documentation tests |152258795471|success|
| Layer2 Rust integration tests |152258794973|success|
| Bundle size check |152258795542|success|
| Publishing pipeline tests |152258795352|success|

The publishing job runs tests, not package publication; no other branch,
deployment or release publication occurred. After this exact green result, CDC
posted the authorized [evidence comment](https://github.com/lykn-lang/lykn/issues/12#issuecomment-7723256244)
and closed issue12 with reason completed. Live readback: state=CLOSED,
stateReason=COMPLETED, closedAt=2026-12-15T04:18:02Z. Remote release still8f04.

### Expanded row walk and selective-publication state

There are5 rows now: original TT-01–03 retained plus2 explicit new Operator
endpoint rows. TT-01–03 remain done with original provenance and the integrated
evidence above; TT-04 is now done. TT-05's issue-closure portion is verified;
its planning-publication portion remains OPEN until actual remote verification.
No row is dropped, converted to no-op or silently deferred.

The separate attached publication transport was created from github/planning
be02f205. It replayed ONLY own d1fd7f31,ed8d533b,36bedcfd,ff6300ef,2c9b4178.
When remote planning advanced, only this OWN transport was cleanly rebased onto
1179c0fd, preserving foreign remote records; canonical shared planning was never
rebased/stashed/reset. Current transport diff is confined to issue12 paths and
necessary maintenance pointers. This actual CI/closure snapshot will be published
first; after remote verification the last reconciliation will close TT-05 and
be published separately. No premature planning-push success is claimed here.

## Selective planning publication verified — 2026-12-14

Actual normal push advanced github/planning1179c0fd to
dbac040c82aee70bd0d68cc68b4db1897a1bb991. Live ls-remote matched exactly;
subsequent fetch succeeded. Separate native gates confirm that published commit
is present in remote history and ALL maintenance-record bytes match canonical
6d9a9132333177fcbfcd572a8f24307f284988fc, each exit0. Only six explicitly selected
own commits were introduced: d1fd7f31,ed8d533b,36bedcfd,ff6300ef,2c9b4178 and
6d9a9132. Transport diff was confined to14 own maintenance paths. Foreign remote
P03 updates stayed in the base; foreign canonical history/CLI untracked records
were neither rewritten nor newly published by this task.

TT-05 is DONE based on actual completed issue closure and verified publication,
not preparation alone. All5 expanded rows are done: TT-01 approved semantics;
TT-02 preserved function/transfer/finalizer/contracts; TT-03 source/docs/delivery/
handoff; TT-04 integrated local/exact hosted gates; TT-05 real issue/planning
outcomes. No row dropped, deferred or converted to no-op. Final status-only
reconciliation is published through the same owned transport and checked again
at handoff; its identity is reported with the final canonical/publication commits.

Endpoint is complete: release8f04 and exact six-job CI success, issue12 CLOSED/
COMPLETED, own records published. Supporting inventory remains3; initial plus7
iteration prompts and both source recovery refs remain preserved. Separate
book/human/package release and legacy residuals keep the owners/triggers already
recorded, without a hidden new assignment or wider programme closure.
