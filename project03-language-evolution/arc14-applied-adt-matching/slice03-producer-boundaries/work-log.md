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
