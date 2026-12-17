---
project: project08-maintenance
arc: arc03-cli-cleanup
status: active
version: "0.7"
planned-release: null
depends-on: []
related: [project08-cli-plugins, project02-language-toolchain-alignment]
---

# CLI cleanup from book review

## Capability and authority

Record and resolve the concrete CLI usability findings from Duncan's
2026-12-14 review, without losing them inside the larger architectural change.
This is a finite initial review batch: the two findings below and their affected
guidance. It is not an indefinitely open implementation arc. New findings may
amend the batch explicitly or receive a later finite slice/arc.

Duncan first requested this maintenance arc, then explicitly expanded the CLI
plugins project to convert Lykn's commands, subsequently allowing a retained
compiler/binary-bound subset. [Project08 CLI plugins](../../project08-cli-plugins/project-plan.md)
therefore owns the conversion, its mechanisms and chapter rewrite. This arc
keeps intake and cross-project delivery reconciliation; it does not duplicate
their implementation or start an independent CLI redesign. Current reconciliation:
CLI-02/CCU-02 consumes actual accepted/delivered Arc07 help proof,1done4open5.
No local source/book mutation, CC assignment or remote action is commissioned
here; CLI-01/mdify/book/batch composition and human UAT remain open.

## Initial findings and primary delivery owners

| ID | Reported / desired behavior | Primary owner and verification |
|---|---|---|
| CLI-01 | Replace `lykn run mdify.lykn input.md` and its `-o output.html` form with `lykn mdify input.md` and `lykn mdify input.md -o output.html` | CLI plugins P08-20/proposed Arc11 owns actual generated setup, own-project support and scoped file access; P08-21/Arc12 aligns the book. Run both invocations and assert stdout/file bytes after the documented setup |
| CLI-02 | Root help currently lists native commands in declaration order; all commands must be alphabetical | RESOLVED by accepted P08-17/Arc07 at deliveredaf817: actual complete root/nested/registered-project arrays, generatedhelp/static controls, Mac/Ubuntu6of6/sole finalPASS; see primary CDC verification |

The [source-grounded assessment](../../project08-cli-plugins/artifacts/research/cli-core-and-shipped-plugins.md)
pins release1435a806/bookc76ab71 and distinguishes observed limitations from
proposals. Today's installer and launcher explicitly refuse a provider in its
own consuming project. CLI-01 is consequently not a two-line prose correction.
The mdify lines are in Chapter36's `1-the-project.md`; its `7-together.md` also
teaches the old invocation. Chapter30's full CLI rewrite and related Chapter31
deployment wording must agree with the selected interface.

## Follow-on intake CLI-03 — absolute test operands (OPEN)

CURRENT final delivery: Arc08 CLOSED9/9/children24/24 at delivered/pushed c659,
sole fresh final technical/delivery PASS, exact-head Ubuntu6/6 and canonical
own-bin workflow. [Actual whole-arc proof](../../project08-cli-plugins/arc08-developer-command-plugins/cdc-verification.md)
completes this follow-on; original five-row cleanup batch stays1done4open5,
all recorded2done4open6. The earlier local/intake statuses below are history.

CURRENT2026-12-14: CLI03 is locally DONE at c6593d20/tree42864c7a from actual
[Arc08 S03 independent source/runtime proof](../../project08-cli-plugins/arc08-developer-command-plugins/slice03-native-test/cdc-verification.md):
current native5/host mapping controls within27/native0, real inside/outside/
parent/nested/default/alias placement and sentinel-preserving collision.
Product full0 at d3 has explicit fixture-only applicability; final Arc08 Linux/
composition/canonical delivery remain open. Original CCU01–05 batch remains
1done4open5; separate follow-on makes all recorded2done4open6. No duplicate
implementation or UAT resumption. This supersedes the OPEN intake status below;
the historical heading/anchor and original owner/source witness remain intact.

CURRENT scope amendment2026-12-14: Duncan explicitly selected “Include the
staging fix in Arc08.” Root approved the bounded mapping/collision/failure
policy in [Arc08 S03](../../project08-cli-plugins/arc08-developer-command-plugins/slice03-native-test/slice-plan.md):
canonical collision identity, normalized logical output placement, unchanged compiler identity, ordinary relative
layout, nested external namespace for outside/parent-relative sources, distinct
source collisions rejected before wipe/write. Primary repair delivery is now
Arc08 S03/same9paths, not a separate maintenance implementation. CLI-03 remains
OPEN until actual independently accepted repair proof; the intake-only decision
below is preserved history superseded by this explicit authorization.

2026-12-14: root explicitly authorized this bounded intake while CLI plugins
Arc08 migrates the developer commands. The original CLI-01/02 five-row batch
remains1done/4open/5; this additional follow-on intake remains OPEN separately,
without commissioning implementation or a new investigation.

Published source witness: [compute_compiled_path at1f538e, lines1217–1223](https://github.com/lykn-lang/lykn/blob/1f538e33443e1cbddd1355b0cfa7da295337d434/crates/lykn-cli/src/main.rs#L1217)
strips a leading `.` then calls `out_dir.join(source)`. An explicitly absolute
source replaces out_dir under PathBuf join semantics, so compiled output can
land beside source. This is a source-attested pre-existing source-only hygiene
defect, not desired behavior or a newly executed runtime witness.

Owner: maintenance Arc03/CDC intake, with CLI plugins Arc08 retaining the
cross-project residual until this Git record is committed. Re-entry: a separately
authorized finite staging repair with explicit inside/outside-project absolute
mapping and collision/error semantics, then focused actual output/hygiene
controls and required validation. No source repair is authorized by this intake.
The optional user scope question has no expanded-fix answer; behavior-preserving
Arc08 therefore retains existing explicit-absolute routing while guarding
ordinary relative operands against accidental newly absolute mapping. Arc08
must not claim universal output hygiene or freeze the defect as a desirable
golden contract. Its [S03 plan](../../project08-cli-plugins/arc08-developer-command-plugins/slice03-native-test/slice-plan.md)
records that bounded disposition; no independent duplicate redesign follows.

The ledger's distinct CLI-03 intake row preserves this open follow-on without
silently changing the original five acceptance rows or relabelling their totals.

## Delivery sequence and non-duplication

1. Parent CLI project agrees the core boundary and provider contract; no choice
   is silently delegated to an implementation context.
2. Its Arc07 delivers alphabetical discovery with the first shipped plugin.
   Reconcile CLI-02 with that actual accepted source and guidance.
3. Its Arc11 delivers ordinary project-owned commands and the mdify workflow;
   Arc12 delivers coherent book/system composition. Reconcile CLI-01 and both
   chapters against the actual accepted entrypoints, not proposed spellings.
4. Perform this batch's own row walk and cross-project composition check,
   retaining any remaining user decisions and explicit residual owners.

No local implementation slice is opened for these already-owned findings.
Prepare one only if new cleanup has a distinct deliverable not owned by the CLI
project; otherwise consume and check the owning slices' delivered results.
Do not duplicate their source edits or manufacture a maintenance acceptance
from a planning link. Detailed implementation/slice sizing belongs to the
primary owner once the design is agreed.

## Acceptance and re-entry

[Ledger](ledger.md) has CCU-02 DONE/4other rows OPEN, using actual primary
[Arc07 verification](../../project08-cli-plugins/arc07-command-catalogue/cdc-verification.md),
not a planning link. Remaining work must verify
generated setup without nested JSON editing, both mdify outputs, permission and
argv/cwd behavior, and affected rendered documentation using the owning
project's applicable evidence. No implicit `-A`, shell fallback, assertion
weakening or replacement of a tooling fix with prose. Preserve historical
plugin/book acceptance and reported failures with their original inputs.

Duncan holds hands-on UAT until conversion and rewritten guidance are ready;
this intake does not resume it. Further review can add concrete findings while
that hold remains. CDC owns routing/design reconciliation with Duncan; a new
implementation assignment or external GitHub action needs its own applicable
authority. All authored helpers remain Lykn; no Python execution is permitted.

## Dated receiving queue — 2026-12-17

CLI-04 / D-2612-KRAC: Project12 Arc02 S01 actual source CI50004838050,
publishing job154139645552 at sourcec0b5acde, failed the existing
`lyk_file_rejects_surface_form_at_top_level` assertion: expected surface/kernel
diagnostic, received `error creating directory target/lykn/test/test/kernel/fixtures:
No such file or directory (os error 2)`. Its sibling passed; all7 add controls
passed. Both tests share the repo cwd/default output, while native test
`wipe_test_out_dir` removes/recreates that output before parent creation.
Those test and runner files are unchanged from exact pre-Arc02c1b. Three focused
default-parallel local reruns each passed2/2; local triggering was not reproduced.
This is a concrete shared-output isolation hazard with an actual hosted failure,
not a claim that source behavior was repaired or a universal diagnosis of CI.

Receiving owner is this finite maintenance CLI intake, separately from accepted
CLI-03 and the original five-row batch. Re-entry: authorize a bounded test-
fixture isolation correction preserving both real classification/diagnostic
assertions, choose separate actual temp roots or supported output directories,
then default-parallel focused execution and normal full/source hosted gates.
Do not weaken assertions, globally serialize tests or redesign the runner here.
The Project12 [independent record](../../project12-language-workflow-hardening/arc02-dependency-config-and-native-setup/slice01-owning-project-resolution/cdc-verification.md)
retains failure/retry evidence and the residual; no implementation is assigned
by this receiving note. Original batch1done/4open/5 is unchanged; adding this
distinct open row makes all recorded2done/5open/7 at this dated intake.

## Version history

- v0.7 — 2026-12-17: receive D-2612-KRAC as separate open CLI-04 with exact
  hosted failure and bounded fixture-isolation reentry; original batch intact.

- v0.6 — 2026-12-14: actual whole-Arc08 endpoint delivers CLI03/c659 with final
  PASS/Linux6/6/canonical workflow; original cleanup batch and UAT holds remain.

- v0.5 — 2026-12-14: consume actual accepted Arc08 S03 proof for CLI03 only,
  all recorded2done4open6/original batch unchanged; preserve source/intake
  history and separate pending arc platform/delivery, no UAT resumption.

- v0.4 — 2026-12-14: explicit user selects Arc08 staging repair; route CLI03
  to S03 with approved bounded policy, retain OPEN until actual proof. Original
  batch/totals/history unchanged; no extra investigation or duplicate project.

- v0.3 — 2026-12-14: authorized finite CLI-03 follow-on intake records a
  source-attested absolute-test-output staging defect and owner/re-entry.
  Original five-row batch remains1done4open5; follow-on1open, all recorded
  rows1done5open6. No implementation, new investigation or Arc08 repair scope.

- v0.2 — 2026-12-14: reconcile actual accepted/pushedaf817 alphabetic root/nested
  help and static registered-command controls from Arc07; CCU-02done/4open.
  No competing implementation, mdify/book/batch acceptance or UAT resumption.

- v0.1 — 2026-12-14: Duncan requested CLI-cleanup intake during book review.
  Recorded CLI-01/02 with real primary owners in the explicitly expanded CLI
  project; no competing refactor, implementation assignment or acceptance.
