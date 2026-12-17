# S01 independent CDC verification

## Technical verdict — 2026-12-17

CDC OpenAI gpt-6.1-sol high independently accepts the bounded implementation
and paired teaching at source `c0b5acde06d0bdd0a6bfb96aa1e382e60e7960ae`,
Book `e7d0d4e96920dd716c784f7ba34e91473154d06b`. No blocking source or prose
finding. All10 rows are independently accepted after actual planning receipt
21b525d4 below. Original held checkpoints and limitations remain historical;
this slice is closed. S02 requires its own fresh pinned input/checkpoint.

Source home `/private/tmp/lykn-p12-a02-source`, branch `codex/p12-a02-source`;
Book home `/private/tmp/lykn-p12-a02-book`, branch `codex/p12-a02-book`.
CC yielded both clean indexes and stopped all author processes before review.
Original author source `af8057260c8dbb2b0f25f8afe4a9661509b7d791` and Book
pin above are retained by each repository's `codex/p12-a02-recovery-s01-author`.
Source rebased cleanly onto live release `2f15f7cb3345cebacde99f05312463bc775d14de`;
`git range-diff c1b83f64..codex/p12-a02-recovery-s01-author github/release/0.6.x..HEAD`
returned `af805726 = c0b5acde`. The two P03 baseline commits affect iterator
lowering/tests, not this patch's CLI/doc paths. No CDC conflict repair occurred.
Both task trees remain clean. Author evidence remains under separate `cc01/`.

## Source review and actual reproduction

Read all changed source, test and guide diffs plus surrounding original contracts:
`add.rs` latest/cache/kind definitions and shared command/error handling,
`main.rs` owning-project lookup and `cmd_add`, raw/effective configuration,
all seven complete `dependency_add.rs` tests, and mapped source guide context.
All three preparation routes pass the same native config path to one
`Command` runner, insert `--config` after the subcommand and set child cwd to
the owner. No shell, global cwd mutation, lossy path conversion, forced auto,
grant, lifecycle flag or dependency was introduced. Latest failure precedes
upsert; fixed-pin cache failure retains the pair; kind failure remains Runtime.

CDC ran with Deno 2.9.6, macOS ARM64, explicit task-bin/Deno/Cargo/system PATH,
standard `/Users/oubiwann/Library/Caches/deno` and retained Turso cache
`/Users/oubiwann/lab/lykn/mycelium/workbench/turso-smoke-cache`. These are warm
cache/platform observations, not cold-cache or cross-platform guarantees.
Outputs below are new source `target/p12-a02/s01/cdc-rebased01/` paths:

| Actual command | Result and evidence |
| --- | --- |
| `make check` | Exit0, `check.log`; actual release recompile of all three crates and five fresh packages, all Rust suites including 7/7 genuine add controls and 1344 language library tests, 1763 corpus tests/94 steps,486 docs; canonical lint/build/citation gates included |
| `make test-publishing` | Exit0, `publishing.log`; actual dist/unit/snapshot and CLI integration population, including add tests, no snapshot acceptance |

The real focused controls cover conflicting parent manual/owner auto Turso0.8.4
without a symlink, clean/idempotent astring consumer42, nested/member paths with
spaces/Unicode and byte-preserved parent/member configs/locks, actual no-version
latest under invalid ambient config, owner manual refusal with written pins,
malformed/no-project/genuine missing package, raw overlay sentinel and Deno's
default/custom-relative/disabled lock selection. Native argv/cwd and failed-kind
unit controls supplement these real routes. Actual source call population is
three helper definitions and three `cmd_add` callers.

## Book and real project reproduction

Read both complete changed lessons (CLI and project structure), preserved plugin
teaching context and source guide changes. Inspected generated HTML passages,
EPUB chapter content and both HTML previous/next links and EPUB navigation.
No browser/ereader visual or human aesthetic acceptance is claimed.
New Book `target/p12-a02/s01/cdc-rebased01/` evidence:

| Actual command/check | Result |
| --- | --- |
| Candidate `lykn test --docs` both exact changed files, `--fence lisp` | Final serialized `fences-03.log`, exit0,5/5 selected blocks,0 skipped; project-structure lesson honestly contains0 Lisp fences; generated tests copied intact into new fences-03 home |
| `make test-build BOOK_TOOL_TARGET_DIR=target/p12-a02/s01/cdc-rebased01/book-tools` | `tools.log`, exit0,fmt/clippy plus15/15 tool tests |
| `make build-mdbook PUBLISH_CONTENT=target/p12-a02/s01/cdc-rebased01/book` | `render.log`, exit0,normal HTML and EPUB; exact destination/log independently confirmed absent before execution; existing mermaid0.5.0/host0.5.4 warning retained |
| Actual `lykn new add-example`, nested `lykn add npm:astring@1.9.0`, repeat and complete lesson `main.lykn` via `lykn run --no-prompt` | `new.log`,`add.log`,`repeat.log`,`consumer.log`: all0,consumer42; `cmp` root manifest versus `project-before-repeat.json` returned0 |
| Fixed-pin nonexistent package in lesson | `missing.log`, genuine registry absence exit1, exact bare/slash pair retained in disposable `add-example/project.json` |
| Separate fresh `failed-latest`, same missing package without version | `missing-latest.log`, actual registry404 exit1; `cmp` manifest versus `project-before-latest.json` returned0 before later kind probe |
| Actual `lykn add jsr:@lykn/testing@0.5.2` with invalid parent `deno.json` | `jsr-kind-invalid-parent.log`, exit0, actual MacroModule result usable via import-macros; parent invalid input retained |

The first independent fence run `fences.log` also passed5/5, but overlapped the
package target's identical artifact refresh. It is retained and not used as
the final serialized evidence. CDC reran only that affected gate after package
completion with new `fences-02.log`. Subsequent source reading established that
docs mode does not honor native test --out-dir: generated staging actually lives
under the config parent's target/lykn/test/doctest. The first two logs remain
valid5/5 execution evidence, but their requested output directories were not
created and earlier disposable generated-test bytes are not claimed preserved.
CDC completed a final normal supported invocation in `fences-03.log`, confirmed
the new destination absent, and copied the actual generated test file from
SOURCE target/lykn/test/doctest to Book cdc-rebased01/fences-03. No later source
command ran concurrently. S02 commands now explicitly snapshot actual staging
after success instead of assuming a flag works. All prior logs/formats remain.

## Preservation and scope boundaries

CC initially repeated the literal renderer destination `cc01/book` in
`render.log` and `render-02.log`, contrary to the unique-command-path contract.
Before the second build CC moved the complete first formats to `book-initial`;
CDC independently verified all three actual EPUBs and logs remain. This is
historical command noncompliance, not a compliant original run or lost artifact.
After the concern, CDC checked the proposed `cc01/book-03`/`render-03.log` were
absent and released that exact new normal build; it passed and all earlier
formats survive. Current acceptance relies on corrected unique-path evidence,
not a waiver. Future concrete renderer commands require the internal new-path
and absence check. No historical render-loss exception is invoked for Arc02.

Valid compact JSON splicing remains explicitly outside this owning-context
repair, not unsupported input. Preserve the exact baseline witness/cause in
`artifacts/baseline-and-residual.md`, D-2612-ACSP and P08 AD-SP01 receiving/reentry row.
Unrelated-settings preservation remains binding and actually tested. Wider
cache/lock maintenance, native onboarding S02, app/renderer and staging Arc03
are not acceptance claims here. No all-add-correctness or universal runtime proof.

## Delivery checkpoint

Fresh pre-integration fetch readback: lang main7f7da5ab, release2f15f7cb,
planning059c22f0; Bookmain8fa1a55d. Candidate pins unchanged after fetch.
Canonical planning reconciliation awaits the actual other-writer handoff;
this independent record is committed only in the owned isolated reconciliation
branch. Remote source/Book CI/publication and final planning receipts pending.

## Actual paired remote delivery — 2026-12-17

Fresh refs remained unchanged, so no second rebase was necessary. Clean release
home fast-forwarded fromc1b to sourcec0b5acde (including already-published P03
baseline2f15), clean Bookmain fast-forwarded8fa to e7d0d4e9. Recovery refs retain
both pre-integration target tips. Normal pushes succeeded and git ls-remote
independently read back exact sourcec0b5acde06d0bdd0a6bfb96aa1e382e60e7960ae
and Booke7d0d4e96920dd716c784f7ba34e91473154d06b. Source main unchanged.

Integrated `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x` rebuilt its own bin
and5 packages (`target/p12-a02/s01/cdc-integrated01/fresh.log`), then actual
`cargo test -p lykn-cli --test dependency_add -- --nocapture` passed7/7 in
`focused.log`. No old installed binary/version label was used as evidence.

[Source CI50004838050](https://github.com/lykn-lang/lykn/actions/runs/50004838050)
at exactc0b5acde completed SUCCESS on attempt2. Original attempt1 had5/6 jobs
green and publishing failed in the pre-existing kernel-only sibling test,
not in the7/7 add controls. Full raw failing job154139645552 is retained at
source cdc-rebased01/hosted-publishing-failed-03.log; the two earlier log-fetch
attempts refused raw escape output/aggregate-incomplete logs and are not claimed
complete captures. `source-ci-attempt02.json` records actual final job state.
One unchanged failed-job-only retry passed the unchanged normal command.

Failure: existing `lyk_runner_kernel_only.rs:43` expected surface/kernel
diagnostic but received output parent creation ENOENT. Both siblings share cwd
and default target/lykn/test, removed by native runner421–427 before separate
parent creation461–467. Both files are byte-unchanged from exact pre-Arc02c1b.
Three default-parallel focused local executions each passed2/2 (`kernel-race-
01/02/03.log`); local failure was not reproduced. The shared-output hazard is
received explicitly as OPEN D-2612-KRAC/P08 CLI-04, with bounded actual fixture
isolation/default-parallel/full-CI reentry. Retry success is not a repair,
transient label, weakened assertion, parallelism change or universal CI claim.

[Book publication50004851966](https://github.com/cnbbooks/lykn/actions/runs/50004851966)
at exacte7d0d4e9 completed SUCCESS: normal build/tool gates, rolling latest
EPUB update and public Pages deploy. Book cdc-rebased01/book-publication.json
preserves actual jobs/steps. Actual uploaded lykn-latest.epub asset894684852,
143721462 bytes, updated2026-12-17T07:55:07Z, digest
sha256:c5c35826e979d012e4d363609efe143ec83e6e98dfbfb1eb82a7e54fb4b57554.
No versioned registry/tag release occurred. Remote delivery A09 is accepted;
canonical planning reconciliation still awaits actual writer handoff, so A10
and formal S01 close/dispatch remain held. Unchanged shared canonical tree is
not rewritten by these source/Book deliveries.

CDC read the complete stable author return and appended evidence, reconciled
all10 rows with actual independent proof and completed the root retrospective.
A08 accepted on corrected current evidence with original render noncompliance,
CDC overlap/output assumptions, all failures and retained-format limits intact.
No semantic refinement was needed (0/5); no source/Book claim is inferred from
this author's attestation alone. Remaining A10 is the actual shared writer gate.

## Ready planning handoff and final live observation

No actual writer-pause confirmation has arrived. Canonical planning remains
clean ate1d0c79d6ef7f1e1cfbd7b4b040cd263eac1ad62,8ahead/2behind live GH
059c22f0043910e4ae0519c6376c3917a1975c70. Recovery refs
codex/p12-a02-recovery-planning=b1429ac9f734192a5e8274a7f60a48868d20f4fe
and codex/p12-a02-recovery-planning02=e1d0c79d preserve the local ranges.
Owned isolated `/private/tmp/lykn-p12-a01-planning-sync`, branch
codex/p12-a02-planning-sync02, prepared retention basefffe15f0d634a688b70259c51b143447e5dd1ba0
plus own technical/checkpoint records, is ready for safe adoption once handed off.
The isolated original preparation remains recoverable on codex/p12-a02-planning-sync.

Range-diff059..e1 versus059..fffe maps all8 local patches:7 exact equals and
one P03 status/history conflict resolution. Both common-base diffs show GH did
not transition active status; local3bf7e589 explicitly closed it. Resolution
keeps that closed transition, both independent v1.55 histories and v1.54 history,
all acceptance/body content. e1→fffe tree difference is exactly7 remote P03 files,
151 added lines,0 deleted lines, including both retained archives. No foreign
P09/P12 content was dropped. Configured editor unexpectedly opened Vim without
a tty during isolated continue; only that owned editor process was terminated,
staged resolution retained and continuation completed with explicit GIT_EDITOR/
GIT_SEQUENCE_EDITOR=/usr/bin/true. No canonical reset/stash/force/merge occurred.

Final live source main remains7f7da5ab0884b7a981252e0665e2bc699c5973d7.
Foreign source delivery advanced release0.6 to538b90af405aacf077c5442bc3ebb92ad1c7fb8c
(`Project two selected objects through one generator iterator`), a descendant
of acceptedc0b5acde; paths are compiler helpers/emitter/iterator tests, no S01
CLI/guide overlap. Foreign Bookmain advanced to37cf4340380adfa5a78416467f90a446bdf2b6c8,
descendant of acceptede7d0d4e9 through248ddff and37cf434, changing only
chapter10/2-type,chapter14/3-library-patterns,chapter21/3-genfunc. Our clean task
branches remain exact reviewedc0b5/e7d and are now behind1/2. No latest-head
acceptance is inferred; recorded S01 CI/publication/asset are its exact historical
delivery checkpoint, not a claim that the rolling asset still names that build.

Safe resume: actual writer confirmation → refresh/revalidate canonical/remote/
dirty/isolated retention (retain any new work), preserve necessary recovery refs,
explicit safe canonical rebase onto the verified prepared history without reset,
normal planning push/exact readback → promptly release other writers via root.
Finish A10 and formal S01 close receipt; then refresh/safely FF/revalidate the
new source/Book composition, re-pin the prepared S02 open set before issuance,
fresh selected CC phase1/readback/checkpoint. No S02 dispatch while A10 is open.
No commands remain running at this yield. The complete S02 draft is source-
grounded and reviewed, but its proposed S01 pins are intentionally not claimed
current after the foreign advance. All Arc02 authority/gates remain unchanged.

## Completed planning handoff and S01 close — 2026-12-17

Operator explicitly confirmed all other planning writers paused and instructed
reconciliation/push followed by whole Arc02 continuation. Fresh fetch found
remote890fc13b654cb8693fc9933fd4a3be76506d220e, including P03's formal published
Slice10 closure. Isolated rebase compared all7 overlaps completely: the same
accepted local closure now has published source538b90af/Book37cf4340 and new
promotion receipts; scope/deferred TB-02/consumer duties agree. Retained the
published progression, its complete historical local composition record and the
original local v1.55 closure-history entry. Nine other prepared patches are
range-diff exact equals; the overlapping close reduces to that retained3-line
history. Recovery e871973d and original e1/b142 refs preserve all original
patches. No foreign acceptance or current endpoint was inferred by timestamp.

Canonical adopted verified21b525d410df87e2ba73095f13c5192e94c4bcad using explicit
`git rebase --onto 21b525d4 e1d0c79d planning`, then normal push succeeded
890fc13b→21b525d4; actual git ls-remote returned exact21b525d4. Tracked tree
was clean/upstream0/0. Foreign initial-readiness-crc.md remained in place,
Git blob hash84520849c5fecc34936813aa10e426fe19aecf05 before/after; newly appearing
foreign untracked iteration01 prompt was left untouched. Root promptly told
Operator other writers could resume, before unrelated S02 work.

A10 is done and S01 formally closes10/10 at that actual planning publication.
Source/Book S01 checkpoints remain exactc0b5/e7d with their successful hosted
receipts; subsequent foreign descendants do not rewrite those observations.
Task branches subsequently fast-forwarded cleanly to source538b90af /
Book37cf4340 for S02 author-readiness, preserving original outputs/recovery refs.
S02 has separate fresh own artifacts, actual composition and read-first intake
obligations; Arc02 itself remains active and Arc03 unopened.
