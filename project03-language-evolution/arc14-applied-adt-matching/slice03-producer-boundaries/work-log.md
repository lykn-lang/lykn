# Slice 03 work log

Times are Central Standard Time on December 22, 2026. Earlier times
below come from Git receipts or the Operator's screenshots. A commit
time records when a checkpoint was saved. An unknown start or end
time stays unknown. New entries identify the work being attempted,
its outcome, and the evidence available after an interruption.

| Time | Work and outcome | Evidence |
| --- | --- | --- |
| 00:38:55 | Saved the opening plan from the promoted compiler and Book. Began checking writable and frozen producers. | Planning `fcbecd29`, compiler `36da0b14`, Book `92919b4` |
| 00:49:59 | Saved the first paired Book lessons. Verified 23 fences, HTML, EPUB, and the link in the in-app browser. | Private Book `c4985f3` |
| 00:52:50 | Saved the promoted-boundary findings, including the inherited Public/browser behavior and the retained baseline checks. | Planning `a332db5c`, [checkpoint](artifacts/producer-boundary-checkpoint.md) |
| 01:08:44 | Saved the follow-up assignment and started the value-origin repair. Ran explicit alias, separate-value, frozen-slot, and recursive field controls. | Planning `8b4d9a8d`, [assignment](cc-prompt-iteration02.md) |
| During preflight | One contributor used Python to write one scratch fixture against the Operator's instruction. Excluded that attempt and reran the same check using a shell-authored Lykn source. Product files were unaffected by that attempt. | Excluded `typed-local-reconstruction.lykn`. Fresh source `typed-local-reconstruction-shell.lykn` under `/private/tmp/lykn-l3-s03-portable.OUG5dA` |
| 01:37–01:39 | Staged the corrected Public/browser origin repair. Independent replay captured 230 observations, with all 92 Public/browser checks matching their expected results. The shared-tree benchmark exposed repeated traversals, so a further correction was started. | Exact c570 stage in `/private/tmp/lykn-l3-s03.KYvlpXZu/origin-c570-stage`, replay in `/private/tmp/lykn-l3-s03-cdc-origin/target` |
| 01:41:32 and 01:43:18 | The Operator captured the app banner and reported sending feedback. The screenshots establish what the app displayed. The triggering condition remains unknown. | Operator's screenshots in this chat |
| 01:44:27 | Saved the bounded portable reconstruction assignment. Native and Public code can validate the same captured number with JavaScript type and strict self-equality. The permitted proof applies only to the direct constructor in the successful branch. | Planning `f899dac2`, [assignment](cc-prompt-iteration03.md) |
| 02:03:00 | The latest screenshot shows the same banner. The already staged Public/browser artifact and planning commits were still available after the interruption. | Operator's screenshot and subsequent local Git inspection |
| 02:05:36 | Inspected the current worktrees. The Public/browser contributor reported that 13 focused tests passed after adding the shared-fact memo and that the depth-24 compile took 0.07 s on warm runs. The native contributor reported 1,413 library tests passing plus checked and stripped runtime verification of the new guard. Both edits were present locally. | Exact working file hashes below. Independent final replay and paired Book update remained pending |

## Resume here

- Compiler worktree `/private/tmp/lykn-l3-s03.KYvlpXZu/compiler`,
  branch `codex/p03-a14-s03-producer-boundaries`. At the 02:05
  inspection the branch still pointed to `36da0b14`; the three
  changed files survived in the working tree.
- Public/browser origin source SHA-256
  `fedbbc1f2a82ea1dd41a77386773d9702f7a8dbb81a9d406429275d2cb27e2b4`.
  Focused test SHA-256
  `9b601204158aadfce88688a3dfcd113dbe30b93a2ed00750ec721d8c863fcd73`.
  Freeze a fresh stage from these files, verify the memo correction,
  and commit the origin changes separately.
- Native reconstruction source SHA-256
  `bcac75f3727a51533a227b8d3e3aaf1bd5a96cf0fb4d494b68e91f9f60f73ada`.
  Keep the isolated native target at
  `/private/tmp/lykn-l3-s03-native-target`. Implement the equivalent
  Public/browser proof, then verify all routes against one frozen
  candidate.
- Book worktree `/private/tmp/lykn-l3-s03.KYvlpXZu/book`, branch
  `codex/p03-a14-s03-producer-boundaries-book`. The last committed
  Book is `c4985f3`; the new applied example exists as a draft in
  `/private/tmp/lykn-l3-s03.KYvlpXZu/portable-probe/book-draft.md`.
- The native frozen-wrapper issue has a separate reproducer. Keep it
  out of the captured-number implementation.

Add an entry before starting each remaining phase and after the
observable result. Record blocked or interrupted work as pending and
retain the last usable revision or file hash. Resume from this file
and the on-disk branch state. The scratch paths are local replay
inputs. The planning commits are the durable record.
2026-12-22 02:07:09 CST

- Recovered the exact Public/browser sources and built a fresh matching
  stage. Saved the origin correction as private compiler commit
  `fae3cfe8`; the native working change was left in the worktree.
- Started the equivalent Public/browser captured-number proof and
  independent review of the memoized stage and native guard. The paired
  Book example and combined gates remain in progress.
2026-12-22 02:08:54 CST

- Independent Sol review accepted the memoized Public/browser stage.
  The same 230 observations matched the preceding functional replay.
  The depth-24 compile fell from 1.863 s to 0.065 s in the independent
  comparison.
- Added the applied Book example and ran the extracted Source in
  stripped native output. It printed `0 g`. The intermediate Book
  fence run reported 23 passing and one failing. The new fence uses the
  still-pending Public proof in the Book test runner. Rerender and rerun
  the full scoped fence check on the paired implementation.
- Started a targeted proof-preservation check. The native draft
  admitted the reconstruction but cleared an unrelated earlier
  `Option<number>` fact across the pure predicate. Both compiler lanes
  will verify that this guard preserves the unrelated fact.

## App restart checkpoint

2026-12-22 09:19:37 CST

The Operator requested a stopping point for the desktop update.
Contributor edits stopped. The private compiler and Book changes
are saved in Git.

| Item | Saved revision | State at the pause |
| --- | --- | --- |
| Public/browser value-origin repair | `fae3cfe8` | Independently verified with the memoized fresh stage. All 92 Public/browser oracles matched. |
| Native captured-number reconstruction | `f9a3fe3d` | Contributor verified 1,414 library tests and real checked/stripped output. The getter ran once and an unrelated value kept its proof. Independent replay of this exact revision remains pending. |
| Public/browser captured-number reconstruction | `04d5fb73` | The preceding source passed 14 focused tests and 28 compile observations. The saved revision adds an effect check for the fallback branch and rejects redirected form heads. That final change and its new negative controls remain unverified. |
| Paired Book | `c4db3d1` | HTML and EPUB built. The stripped native example printed `0 g`. The two chapters passed 24 scoped fences against the pre-correction Public compiler. |
| Separate native frozen-wrapper finding | `ef144c05` | [Recorded with a reproducible case](artifacts/native-frozen-wrapper.md). |

Resume from compiler `04d5fb73` and Book `c4db3d1`. First add the
effectful fallback and redirected-operator regressions, rebuild the
native compiler and fresh Public/browser stage, and replay them.
Then run the independent combined matrix, retained Slice 01/02
controls, `make check`, pinned 108 KiB size gate, final Book fences
and rendered link in the in-app browser. The existing
`portable-5305-stage` copy is the preceding candidate; its results
must not be used for the final Public change. No promotion occurred.

## Cross-machine restart

2026-12-22 15:48 CST

The Operator continued Autonomous Mode with the same assignments.
The source checkout is now `lang/.worktrees/p03-a14-s03` on the
named compiler branch at `04d5fb73`, three commits ahead of the
fetched release. Planning resumed from `6a8b7b55`. The paired Book
branch was absent from the fetched Book refs. Preserve the pending
`c4db3d1` replay until that revision is available.

Resume [iteration 03](cc-prompt-iteration03.md) with Luna 6 High CC
owning the focused Public regression tests and Sol 6.1 High CDC
independently checking the checkpoint and subsequent test changes.
Use fresh outputs on this machine. The previous machine's scratch
trees are unavailable. Keep the separate native wrapper finding and
all promotions outside this work.

2026-12-22 15:50 CST

The detached `04d5fb73` checkout passed `make bundle-size-check`
with the official checksum-verified Deno 2.7.7 and frozen esbuild
0.27.4. The baseline was 27,906 gzip bytes and the candidate 102,493
of 110,592 bytes. The existing astring export-order warnings remain.
`make fresh-artifacts` and `bin/lykn dist` succeeded. The source,
build and dist copies of `expander-core.js` hashed to
`587e9ea33036ba4256a6528ba74928a536f746db554a5bab9bb1fba82e24a1f3`.
The tracked embedded compiler still carried the Slice 02 hash
`204babdb15f86bccf7db52d91a872cc08a4af2994ac64e0c2c48dd48e1fd55ee`.
CC will synchronize the tracked copy alongside the regression tests.
Rebuild before combined replay. The original 31-source Slice 02
matrix has not been located in the fetched planning history.

2026-12-22 15:53 CST

Rebuilt the optimized CLI after synchronizing the mirror and clearing
the isolated builder's release package for `lykn-lang`. The CLI hash
is `13dc72efa46cf5ddca7805276be5022ac91ac2e95ff8795496e3bf53b7f931e9`.
The source, tracked mirror, materialized cache, build and dist expander
all match the source hash above.

The first replay used a fresh `XDG_CACHE_HOME` that also hid Deno's
cached astring package. Exclude its 48 Public/browser load failures.
With `DENO_DIR` set to the existing Deno cache and the native cache
still isolated, the [fresh staged replay](artifacts/restart-boundary-replay.log)
produced 120 observations. Compared with the [promoted log](artifacts/producer-boundary-replay.log),
112 summary lines match exactly. All eight changes concern the shared
child direct write and applied call across Public/browser and both
profiles. They now reject the invalid argument before execution.
The unchanged rows include expected diagnostics and runtime failures.

CC verified the new regressions against two deliberately weakened
staged copies. An incremental build retained one mutation and caused
a spurious 14/15 failure. Rebuilding from clean staged inputs restored
the expected hash and yielded 15/15. CDC is independently replaying
the controls. Started `make check` on an isolated copy of the two-file
candidate and a separate replay against the Slice 01 archive.

2026-12-22 15:55 CST

Saved the mirror and regression tests in private `10133c21`. The two-file
diff matches the tested checkout. The first combined `make check`
exited 2 after 1,874 JS/Lykn passes and one failure. The existing
callable test at line 77 still rejects a mutated return but gets a
generic constructor mismatch. Documentation tests did not run.
The committed citation check passed. Opened [iteration 04](cc-prompt-iteration04.md)
to restore the specific diagnostic. CDC separately found that selecting
a frozen owner on Public/browser blocks the captured-number example.

2026-12-22 15:59 CST

Independent CDC at `10133c21` verified the [108 original-profile
observations](artifacts/restart-reconstruction/README.md), 15 focused
tests and all 1,414 native library tests. An earlier library run passed
1,379 with 35 cache permission failures. The successful run isolated
the native cache. The [Slice 01 comparison](artifacts/restart-s01/replay.log)
matched all 380 rows under the documented comparison, with 28 changed
compile diagnostics. The archived S02 replay inputs are still pending.

The first iteration 04 proposal moved both effect checks before the
generic mismatch. It passed 24 focused tests. CDC compared the
[baseline](artifacts/restart-reconstruction/iteration04-baseline.log)
with the [first proposal](artifacts/restart-reconstruction/iteration04-candidate.log)
using [eight cases](artifacts/restart-reconstruction/iteration04-probe.lykn).
Literal `42` in an `Option` return lost its mismatch diagnostic when
a mutation or an opaque call preceded it. Retain that evidence and
narrow the change to a missing result fact with a mutation. Recheck
the same two Public entry points, then the full gate.

2026-12-22 16:02 CST

The broad reorder passed the existing combined suite but failed the
new diagnostic comparison. The narrower implementation is committed
locally as `db0b325e6cdd821fddaead29c1c994a43cb817e8`. CDC independently
accepted the [corrected comparison](artifacts/restart-reconstruction/iteration04-corrected-priority.log)
with only the two intended mutation messages changed. All 25 focused
tests, 1,414 library tests and 108 captured-value checks passed. The
inherited selected-profile discrepancy is unchanged.

The final checker in source, embedded, fresh cache, build and dist has
SHA-256 `c9151fc43f6e3b3bba0ff569b3045e6c343cbecb05d6ad1f6d9f03634b004b02`.
The optimized CLI hash from both builds is
`bdd97bb41f9ec4a3d57e710f1ca705c21195539213d00758e5ff991b9bef7b70`.
Final CC replay produced byte-identical Slice 01 observations and
Slice 03 boundary log against the archived restart results. The pinned
[size gate](artifacts/restart-reconstruction/browser-size-final.log)
passed at 102,509 gzip bytes. The committed citation gate passed.

The final combined gate started with the production diff frozen. CC
added the last two test assertions during the release build, before
lint and test discovery. The three-file diff was then identical to
the independent checkout and the commit, SHA-256
`3184b3585e13fcefa90be06f7b53eb76bf85de726209188f92c92bc69330d1d5`.

2026-12-22 16:03 CST

Final `make check` exited 0, including the Rust suites, 1,876 JS/Lykn
tests with 121 steps and 495 documentation examples. The new callable
diagnostic regression ran. The private checkpoint stays open.

Resume with the [selected-profile finding](artifacts/restart-reconstruction/README.md#frozen-profile).
Preserve the independent [native wrapper finding](artifacts/native-frozen-wrapper.md).
Recover the exact Book branch at `c4db3d1` and the 31-source S02 matrix
from the original workstation before claiming those replays. The final
paired Book, browser navigation and package-consumer composition checks
remain outstanding. No release, push or publication occurred here.

2026-12-22 16:04 CST

The Operator fetched the paired Book branch. Its two commits descend
directly from Book main `92919b4`. Opened an isolated checkout at
`c4db3d105cb7c9ab68a7cc4027031af7a4cceb13` for the scoped fence,
runtime, HTML, EPUB and navigation checks against compiler `db0b325e`.
The original branches and promotion hold are unchanged.

2026-12-22 16:07 CST

The [paired Book replay](artifacts/book-restart.md) passed 24 enabled
fences, 15 tooling tests and both renderers. CDC reproduced 40 runtime
outputs and eight frozen-profile rejections. Both links and targets
were present in each format. In-app navigation was blocked for the
local file URL. The Book transfer is complete. The selected-profile
finding, native wrapper finding, S02 inputs and remaining composition
work retain their previous dispositions.

2026-12-22 16:08 CST

Opened [iteration 05](cc-prompt-iteration05.md) after Operator approval.
Fetched planning, the task branch and release. Local source `db0b325e`
is five commits ahead of release `36da0b14` with no divergence. Start
from the eight confirmed frozen-profile Book rejections. Keep ordinary
compiler behavior and unrelated macro holds under independent review.

2026-12-22 16:11 CST

CC and CDC independently reproduced the two separate gates. An ordinary
generic module accepts the Book guard but rejects standalone `js:typeof`
in the L2 value check. The frozen producer rejected both in its earlier
macro check. The monomorphic standalone example worked only in ordinary
mode. Preserve the L2 boundary.

CDC also found that the ordinary reconstruction proof could trust a
replacement macro registration or a user macro named `typeof` that
redirects the generated head. With the identity expansion and the
string `"number"`, the guard compared the string directly to itself
and constructed a purported numeric case. Check the operator at both
the frozen visitor and the reconstruction proof. A separate Luna 6
High CC is exercising the minified browser bundle under Deno.

2026-12-22 16:18 CST

CDC accepted the [iteration 05 repair and evidence](artifacts/typeof/README.md)
at compiler `725bccc4`. Both strict Public and browser now run the Book
guard with a selected frozen producer. The Book matrix reached 48/48.
The reviewer retained the four ordinary local-alias runtime failures
observed on both revisions. The initial driver callback needed an
explicit return. For the separate docs run the CLI needed its compiler
configuration beside the checkout. Both corrected runs passed.

Full checks, retained controls, the rebuilt classic browser bundle
and pinned size passed. GitHub refs were unchanged at the commit check.
No Book edits, release changes or pushes. Keep the [native wrapper](artifacts/native-frozen-wrapper.md)
separate. The original S02 replay inputs and remaining composition
work are still outstanding.

2026-12-22 16:20 CST

Opened [iteration 06](cc-prompt-iteration06.md) for the native frozen
wrapper. Fetched planning, release and the task branch. Source
`725bccc4` contained release `36da0b14` with no divergence. Reproduced
the [original finding](artifacts/native-frozen-wrapper.md) on the same
release-mode CLI as iteration 05. Ordinary check rejected the use.
Frozen check accepted, checked output threw for a string return and
stripped output printed `changed`.

2026-12-22 16:25 CST

CDC's independent controls exposed a related failure on guard
fallthrough. A later arm could pass the whole wrapper or its alias to
a typed formal under both native profiles. The coordinator reproduced
that result and the same issue through an earlier [child alias](artifacts/native-wrapper/controls/resident.lykn).
CC is covering all three uses in the same repair. Require that a
frozen scalar still works alongside a changed sibling, and when
another case has a reference at the same field index.

2026-12-22 16:32 CST

CDC [accepted iteration 06](artifacts/native-wrapper/independent/verification.md)
at `ade5f1bc`. All 112 independent expectations matched. The
[combined checks](artifacts/native-wrapper/README.md) passed with the same
diff in all three worktrees. The 120-row replay now rejects a stale
selected number in three native frozen rows. CDC's supplemental alias
trial exposed an unchanged [ordinary late-alias case](artifacts/native-wrapper/ordinary-late-alias.md).
The coordinator confirmed the checked throw and stripped string on
both revisions. Keep it separate from the accepted frozen and guard
repair. No promotion, push, Book edits or slice closure.

2026-12-22 16:38 CST

Opened [iteration 07](cc-prompt-iteration07.md) at compiler `ade5f1bc`
and planning `a75fe9bf`. GitHub refresh confirmed no divergence from
release `36da0b14`. Rebuilt the saved ordinary witness. Check accepts,
checked execution throws on the string return and stripped execution
prints `changed`. The selected frozen Crate rejects at 15:37.

2026-12-22 16:41 CST

The original bound seed encounters a separate constructor restriction
on the JS routes. A [standalone seed](artifacts/ordinary-alias/controls/direct.lykn)
makes the same stale argument observable in Public and browser under
both profiles. Checked execution throws in all four compilations.
All four [no-mutation controls](artifacts/ordinary-alias/controls/direct-pure.lykn)
print 7. Opened the [parallel JS portion](cc-prompt-iteration07-public.md)
with separate file ownership. The coordinator expanded the comparison
from 80 to 120 to 160 observations and verified the actual baseline
bundle separately.

2026-12-22 16:49 CST

The first native candidate rejected a valid fresh inner binding.
CDC also found that both revised checkers missed the second name
in a grouped bind. A stale value could borrow a fresh outer binding's
proof and the reverse case rejected a valid call. The coordinator
reproduced the scope distinction with [seven controls](artifacts/ordinary-alias/scope/replay.lykn).
CC revised both implementations to process the group in source order.
The [first full run](artifacts/ordinary-alias/attempts/make-check.log.gz)
stopped in the kernel-only runner on a directory creation error. Its
two tests share a directory. Both [passed serially](artifacts/ordinary-alias/attempts/runner.log.gz).

2026-12-22 16:51 CST

The broad JS trial conflicted with an existing runtime assertion for
shadowed Reflect. Restricting traversal to new aliases missed both
earlier aliases and the original wrapper. CDC reproduced eight throws.
The [amended brief](cc-prompt-iteration07-public.md#review-amendments)
requires a diagnostic at the typed call and retains an executable
dynamic control. The replacement tracks names whose applied facts
were discarded. It leaves genuinely dynamic subjects alone.

2026-12-22 16:53 CST

The [coordinator comparison](artifacts/ordinary-alias/controls/README.md)
passed 160 observations, 70 scope checks and 16 bundled checks. The
prior wrapper, reconstruction, S01 and Book controls replayed. Six
ordinary native rows in the 120-row boundary comparison gained a
diagnostic at the argument while retaining the return error. The
browser bundle grew by 636 gzip bytes to 103,263.

2026-12-22 16:54 CST

The full run on that draft passed, but CDC identified a
[separate nested match](artifacts/ordinary-alias/independent/inputs/nested-unproved-match.lykn)
that dropped the unproved child on both JS entries. Extending the
bundled checks [reproduced two failures](artifacts/ordinary-alias/attempts/82d3387/extended.json).
CC preserved that information in copied lexical scopes, including
through a local alias. The coordinator rebuilt all outputs and
repeated the full comparisons.

2026-12-22 16:57 CST

CDC reported zero mismatches on the final five-file diff. The new
[bundle controls](artifacts/ordinary-alias/bundle/extended.json) passed
12/12 alongside the original 16. Final gzip size is 103,381 bytes.
The 160, 70, 112, 120, 380, 108 and 48 row comparisons and the
scoped fences retained the dispositions above. Some raw warning
streams differ in the order of unused-binding diagnostics.

2026-12-22 16:59 CST

The final [independent review](artifacts/ordinary-alias/independent/verification.md)
accepted 260 primary observations and 48 supplementary observations.
The [combined gate](artifacts/ordinary-alias/README.md) passed after
serializing Rust tests. A GitHub refresh showed no incoming release,
task or planning commits. The five-file compiler commit `11a59fa8`
matched both detached diffs and passed the post-commit citation check.
Iteration 07 is accepted locally. S03 composition, the live Book check
and promotion remain separate.

## Iteration 08 · composition and Book verification

2026-12-22 17:20 CST

Two Luna 6 High CC contexts covered [ABI](artifacts/composition/abi/README.md)
and [composition](artifacts/composition/matrix/README.md). The ABI lane
replaced an excluded handwritten JS attempt with compiled Lykn.
Sol 6.1 High CDC [independently held acceptance](artifacts/composition/cdc/review.md).
The [Book checks](artifacts/composition/book/README.md) included both
live destinations. The [promoted comparison](artifacts/composition/retention/README.md)
isolated the native recursive failure to the frozen-wrapper checkpoint.
The [combined disposition](artifacts/composition/README.md) keeps that
repair ahead of applied match-result support. The historical 31-source
packet remains unavailable. No compiler or Book edits or promotion.

## Iteration 09 · native match alternatives

2026-12-22 17:31 CST

Luna 6 High CC reproduced the named-tail failure before fixing native
path state. Sol 6.1 High CDC [accepted the detached patch](artifacts/cross-arm/review.md).
The [coordinator replay](artifacts/cross-arm/README.md) recovered all
nine regressions, retained the failed guard and alias controls and passed
the full gate with loopback available. Fixed the order of steps in the
earlier replay instructions after a missing cases manifest stopped a
classic run. Source commit `643f8b68` passed post-commit checks. Opened
the [conditional result work](cc-prompt-iteration09.md) on that base.

## Iteration 10 · typed match results

2026-12-22 17:44 CST

Two Luna 6 High CC contexts handled native and Public/browser analysis.
The first independent preview exposed invalid native throw syntax and
a Public result inferred from unreachable code. Both were corrected.
Sol 6.1 High CDC [accepted the combined patch](artifacts/typed-match/REVIEW.md).
The [verification record](artifacts/typed-match/README.md) reconciles
five intended S01 changes and retains a separate late-declaration
control. The reviewed diff matches `5b895dcd`. The full gate, 66
committed citation checks by document and the pinned browser budget
passed. Release and remote refs remain unchanged. Review the teaching
example and settle the missing historical packet before slice close.

## Compiler integration · 18:08–18:17

After refreshing GitHub, the coordinator fast-forwarded the clean
release checkout ten commits from `36da0b14` to `5b895dcd`. Full
checks, the pinned browser budget, CC composition and publishing,
and independent CDC review passed. The [integration record](artifacts/compiler-integration/README.md)
retains the first sandbox failures and successful retries. A second
fetch confirmed the base before the release-only push. All six jobs
passed at the pushed SHA, and the remote tip still matched after CI.
The teaching review and historical packet disposition remain open.

## Iteration 11 · December 22, 2026

Refreshed both remotes and confirmed compiler `5b895dcd` on the
release branch, paired Book `c4db3d1` and planning `9ccf7ae0`.
The [assignment](cc-prompt-iteration11.md) separated Book CC,
retention CC and independent CDC. The coordinator owned the
historical search, extra position tests, browser and planning records.

The [teaching revision](artifacts/teaching-close/README.md) is local
Book `9c769baf`. Both destinations worked in the rendered Book. The
[replacement replay](artifacts/retention-close/README.md) and
[coverage map](artifacts/closure/README.md) separate source recovery
from behavior. The initial failures, including opaque return proof,
indirect `Choice` construction and the browser helper drafts, are
retained. The live rerun passed 56/56 at 18:26. At 18:28 the four
position logs agreed. The first planning link check's read scope
excluded sibling projects. Rerunning with read access to planning
resolved all 192 local targets in that draft.

The [independent review](artifacts/closure/independent/initial-review.md)
added both infinity signs to the guard checks. Registered the sign
and conditional discrepancies as D-2612-UMIN and D-2612-MCON in
the [discovery register](../../../backlog/discoveries.md).
No compiler changes, branch promotions or remote writes in this pass.

At 18:37 the [independent verdict](artifacts/closure/independent/final-review.md)
accepted all ten rows, including the named substitute coverage.
Closed Slice 03 and updated the Arc14 plan and ledger. Arc acceptance
and Book promotion remain separate.
