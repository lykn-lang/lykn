# Arc06 final integration execution

Date: 2026-12-13. Author: Luna6/high CC; Operator: Duncan. Intake and transport follow the
initial `final-integration-cc-prompt.md` and correction `final-integration-cc-prompt-iteration01.md`.
The correction narrows historical reading only; the transport, product scope and
gates are unchanged.

## Intake and Git population

Candidate: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang`, branch
`codex/cli-plugin-onboarding-integration`, initial HEAD
`8a9a4e74db06e3e1ae5e2ceea7a469e53fa0f43a`, clean before transport. Pinned
release is `release/0.6.x` at the same commit. Feature source remains frozen at
`codex/cli-plugin-onboarding` / `3627901409018217552adb5d8b664512445f427a`.
Book sibling remains read-only at `c29c39c05633f19b710d1a1cb312f217e6299a8d`.
Planning has concurrent Arc04 edits and S04 prestate artifacts; these were
observed and left untouched.

Complete native `git cherry -v release/0.6.x codex/cli-plugin-onboarding`
returned 27 `-` patch-equivalent commits and exactly these 12 `+` commits, in
transport order. Raw commit bodies, authorship/trailers, paths, and diffs were
queried from Git; existing raw capture is
`final-integration-transport-diffs.raw`. The correction limits full semantic
review to actual release/feature overlap and relevant callers/tests, rather
than a repeat reading of the full 14,846-line historical series. The 27/12
population result is retained above and was re-run immediately before transport.

1. `b76773e5f0f8adf1b13ca68b7107362362904d75` — feat(cli): add local plugin onboarding
2. `317ea793ee1f41eb1b0ddada005693be7753e00e` — fix(compiler): decode file URL paths natively
3. `5083dadb7013223286f503fbeef32e02cb570818` — Complete current-host local plugin onboarding
4. `6bf3831deb9915df566fc5cdbc17f96b4f73d0fe` — Complete correction04 onboarding oracles
5. `0f9360eff4408c136e6f01d872c920588def27cc` — Add registry-backed plugin onboarding
6. `db9c5f45acc8ad74b7a5628a365f4cee6d3f0878` — Reshape registry add option arguments
7. `4112f7cca3565a0dbb8f386c49a9d5e30c7f2dbd` — Preserve registry preparation state and commit lock before activation
8. `287ad0699e953654ee1a058492b90a66269294b2` — Make registry preparation marker oracle discriminating
9. `593a0a1d9cf2348ba095ae755403e3ccf6089926` — S03: Add versioned plugin command profiles
10. `dc121515e1ee748ab0ffbc1b6da7dd982ffd2d18` — S03: Close provider metadata admission gaps
11. `9c569237bff73a1c7c8c06948a057d4c754061be` — Validate registry capability scopes before activation
12. `3627901409018217552adb5d8b664512445f427a` — Clarify provider metadata field representations

The actual overlap review covered complete zero-context deltas for `dist.rs`,
`main.rs`, `crates/lykn-lang/src/expander/embedded.rs`,
`tests/plugin_create.rs`, README and CLI guide, plus actual deltas on plugin
configuration/dispatch, package store, and package-dist tests. Relevant callers
and test contexts were reviewed for source module admission and nested workspace
ownership, local vs embedded compiler preflight, embedded-cache readiness and
serialization, provider command creation, registry lock-before-activation,
metadata validation, and public dist emission. README's plugin and planning
routing additions and guide source-import prose conflict with release material;
the known composition below retains the release-only prose while adding the
onboarding reference. Any new conflict discovered during cherry-pick is read
in full with its caller/test context before resolution.

Unchanged feature behavior is carried by the already loaded independent S01–03
and S05 evidence. The final composed tree will be checked against both pinned
release8a9 and frozen feature362. This intake is not an acceptance disposition.

## Binding composition

Use twelve native `git cherry-pick -x` operations in listed order. Preserve
commit messages, adjacent Codex/Billo AI trailers and `-x` provenance. For
`dist.rs`, retain release source-module resolution, collision inventory, nested
workspace ownership and nested-member parameters; graft static plugin
candidate/installation and strict v2 metadata admission while passing each
member's actual nested inventory to live output discovery. For `main.rs`, keep
release standalone source-import refusal, deepest-member selection and strict
per-expression/kernel preflight; add plugin Add and `TestCompiler` at the JS
compiler stage while keeping embedded current-project compilation distinct.
For embedded materialization, preserve the public `Result<PathBuf>` API and
release lock-before-readiness serialization and 16-worker cold test; adapt
feature freshness checks and stale-cache test to the unit helper. For plugin
creation, preserve separate-process copy and color environment handling while
adding generated profile/current-host tests and their before-add and runtime
oracles. Preserve release planning routing and import/run documentation while
adding provider v2 and onboarding prose. All other release-only behavior and
unrelated compiler/CI/source-module changes remain intact.

## Transport and gates

Transport result, old-to-new mapping, final HEAD/tree, resolved paths and
explanation of each actual overlap will be appended below. Then inspect the
final delta against release8a9 and feature362. Run exactly one unchanged
candidate `make check`, recording raw output, exit, environment/cache and
executed denominators including affected plugin add/package/dist/create,
scaffold, source module import, test compiler, and embedded materialization
populations. Freeze source and outputs, hash the freshly rebuilt checkout
`lang/bin/lykn`, and run the whole-book `test --docs src --fence lisp` from the
actual read-only sibling book cwd with ordinary unset DENO_DIR and
XDG_CACHE_HOME. Record before/after binary hashes, book identity/status,
population and exit. Return source/build/book-output leases before independent
review. No remote push, CI, release, or book integration is authorized here.

## Transport integrity hold — 2026-12-13

The first exact twelve-argument `git cherry-pick -x` invocation failed with
exit 128 before a source commit was created. Native Git reported `unable to
unlink old` for `dist.rs`, `main.rs`, `plugins.rs`, guide and examples README,
`unable to create file` for `onboarding.rs` and `plugins_add.rs`, then
`fatal: cherry-pick failed`; this checkout is outside the default writable
roots. A retry of the same twelve-argument command also exited 128 with
`cherry-pick is already in progress`. After a status inspection showed a clean
short status and in-progress sequencer, `git cherry-pick --continue` exited 1:
it created only commit `21195454ce443ad5d0c0f144e3666b3cf315b902`, whose parent
is release8a9 and whose subject/body/trailer identify source commit
`317ea793ee1f41eb1b0ddada005693be7753e00e`, then stopped at 5083 conflicts.
Its tree does **not** contain `crates/lykn-cli/src/plugins/onboarding.rs` or
`crates/lykn-cli/tests/plugins_add.rs`, although original b767 adds both. Thus
b767 has not been successfully transported and the sequence is out of order.
No `git add`, `commit --only`, cherry-pick skip, abort, reset, conflict
resolution, or source-file recreation has occurred.

Current sequencer: `CHERRY_PICK_HEAD=5083dadb7013223286f503fbeef32e02cb570818`.
The staged changes are the 5083 compiler/local-host additions; unresolved paths
are modify/delete `onboarding.rs` and `plugins_add.rs`, and content conflicts in
`crates/lykn-lang/src/expander/embedded.rs`, `docs/guides/15-lykn-cli.md`, and
`examples/plugins/README.md`. Candidate HEAD is still `21195454…`; full native
`git status` confirms the sequencer remains active. All source mutation is held
pending root-directed controlled recovery that preserves the failed-attempt
history. No Mac or book gate has run.

Root authorized controlled aborted-transaction recovery (no product scope or
intake change). All native Git mutations in this protected codehome use
`require_escalated` up front. Preserve the failed attempt at
`codex/cli-plugin-onboarding-transport-attempt01` pointing to 21195454; then
abort only the active no-resolution cherry-pick, verify clean HEAD 8a9 and no
sequencer, and restart the exact twelve commits once with escalation up front.
After the first b767 transport, verify its parent/stat/tree contains both
`onboarding.rs` and `plugins_add.rs` before advancing. On any transport error,
stop and inspect actual status rather than continuing blindly.

## Successful transport and composition

Recovery receipts: the failed attempt is preserved at
`codex/cli-plugin-onboarding-transport-attempt01` =
`21195454ce443ad5d0c0f144e3666b3cf315b902`; authorized abort returned the
integration branch to clean 8a9 and removed the active cherry-pick state. The
restart applied b767 separately and verified its parent was 8a9 and its tree
contained both required new files before transporting the remaining sequence.
The final twelve native `-x` mappings are:

| Feature commit | Transport commit |
|---|---|
| b76773e5f0f8adf1b13ca68b7107362362904d75 | 664998072590d527d4c3321cbed2a91d76aeb254 |
| 317ea793ee1f41eb1b0ddada005693be7753e00e | 5234583ed5277be259e0b8c8f5af2be0475a1a90 |
| 5083dadb7013223286f503fbeef32e02cb570818 | 85e574d3636bacd01703f7d9896a6eabfa935e5b |
| 6bf3831deb9915df566fc5cdbc17f96b4f73d0fe | e8a0d031ad59d0648e4b1849bc6723ed33e8002f |
| 0f9360eff4408c136e6f01d872c920588def27cc | 59db6539dcf06872e08f8d5feb60d39477d9056b |
| db9c5f45acc8ad74b7a5628a365f4cee6d3f0878 | ef6f9a695aeb8da8fae1b44fec09f9e791ac54b9 |
| 4112f7cca3565a0dbb8f386c49a9d5e30c7f2dbd | 44bc9955f78c7c9702dbc11996b7c3c0dce988ed |
| 287ad0699e953654ee1a058492b90a66269294b2 | 4be453a00fc36d0465e5aa64c5b7003da19662c8 |
| 593a0a1d9cf2348ba095ae755403e3ccf6089926 | 9014622bd67b1640cb016b4ba000c9e556516f74 |
| dc121515e1ee748ab0ffbc1b6da7dd982ffd2d18 | 9738a706a38831885a316fcf535c727cd3266d3a |
| 9c569237bff73a1c7c8c06948a057d4c754061be | 4dee54e3ae73bbe77edc6b89738a8e67212a4d65 |
| 3627901409018217552adb5d8b664512445f427a | f091646f03e9f20656b58bf242d9474349a8908d |

Only one transport conflict required a resolution, in
`crates/lykn-lang/src/expander/embedded.rs`. Final resolution retains the
release `materialize_packages() -> Result<PathBuf>` and unit-returning helper,
creates the cache directory and acquires `.materialize.lock` before checking
readiness, keeps the lock through extraction, retains the 16-worker cold-cache
test, and adds feature exact metadata-byte readiness, stale refresh with
sibling preservation, and current-metadata cache-hit tests. The 5083 guide and
examples README auto-merged without unresolved conflict and retain release
source-import prose while incorporating onboarding.

Final delta inspection found `plugin_source_candidates` had auto-merged without
the required nested workspace inventory, unlike selected installation and the
release build/dist callers. A separate explicit-path commit
`941ebd390e8bcff27bf5b41a0c42d84b06256680` fixes this: candidate discovery
borrows the package inventory, derives `nested_workspace_members` per candidate,
passes it to `live_js_outputs`, and clones only owned result fields. Its
message carries both Codex and Billo AI trailers. No other semantic composition
repair was needed.

Composed candidate is clean at HEAD
`941ebd390e8bcff27bf5b41a0c42d84b06256680`, tree
`39bb9aff214d6715b44c4d942c130a0999f36fb2`. Against release8a9, the final
delta is 38 paths, 10,027 insertions and 1,285 deletions. Against feature362, the
reviewed deltas are release-preserving source-module import/collision/nested
workspace handling in dist, standalone run refusal/deepest-member selection/
strict per-expression test preflight in main, Unix separate-process executable
copy and color environment setup in plugin creation, source import/run prose
and planning routing in docs, and lock/API/concurrency behavior in embedded
materialization. The candidate includes the accepted S01–03/S05 feature tree
apart from these deliberate release-preservation differences and the nested
inventory correction. No unrelated Arc04, S04, compiler, CI, or release-only
paths were staged or changed.


## Gate-format retry and metadata correction

The first single final `make check` attempt used `DENO_DIR` and
`XDG_CACHE_HOME` unset and exited 2 during the formatting check, after release
build and Clippy passed. It did not reach any product test targets. Complete raw
output is `final-integration-make-check.raw`; rustfmt requested only its exact
single-line layout for the nested `live_js_outputs` call. The matching style
change is currently committed in `eaf36710bdef711198092f6fae4c672784bd86ae`.

An initial unverified transcription of the 941 commit hash in this record was
wrong; the corrected value above was checked against native Git receipts.
Independent review flagged a blank line between the two required co-author
trailers in composition commit `941ebd390e8bcff27bf5b41a0c42d84b06256680`;
`eaf36710…` also used separate `-m` paragraphs for those trailers. No source
or test behavior is implicated. Root directed preserving both existing refs
and constructing an equivalent candidate from transport tip
`f091646f03e9f20656b58bf242d9474349a8908d` by no-commit cherry-pick of both
composition commits, then making one explicit-path commit with a full message
file and the two trailer lines adjacent. The exact candidate tree must equal the
existing eaf tree before retrying the single full gate.

Root-directed metadata repair is complete on
`codex/cli-plugin-onboarding-integration-v2`. It starts at transport tip
`f091646f03e9f20656b58bf242d9474349a8908d`; native no-commit application of
941 and eaf produced a one-path index whose `git write-tree` was exactly
`c00f75c0e9025ee9652f4380b4ba57574909e09e`, equal to the original eaf candidate
tree. Root-supplied `/private/tmp/lykn-cli-onboarding-composition-commit.txt`
was used verbatim. New commit is
`14141fd4ca44a14d3f57c00710606152a2410b27`, parent f091, tree
`c00f75c0e9025ee9652f4380b4ba57574909e09e`; its full body has the two required
co-author trailers on adjacent lines. The v2 branch has all twelve verified
transport commits and the explicit composition commit in ancestry, while
`codex/cli-plugin-onboarding-integration` remains at eaf/tree c00f and the
failed-attempt backup remains at 21195454. Long status is clean. This is the
candidate for the one full gate retry.

## Final gate receipts on corrected candidate

Candidate `codex/cli-plugin-onboarding-integration-v2` was clean at
`14141fd4ca44a14d3f57c00710606152a2410b27` / tree
`c00f75c0e9025ee9652f4380b4ba57574909e09e`. The one full `make check` retry
exited 0; raw stdout/stderr is `final-integration-make-check-retry.raw`. Its
chain reported fresh release build, Clippy, formatting, Lykn syntax/lint,
Rust tests and documentation tests all passed. Relevant populations: binary
unit suite included one `test_compiler` bridge; CLI targets had plugin_create
11/11, plugins_add 15/15, plugins_package 1/1, plugins_package_dist 9/9,
scaffold_runway 2/2 and source_module_imports 10/10. Embedded unit tests
included cache readiness, concurrent 16-worker cold materialization, matching
metadata hit and stale metadata refresh. The normal Lykn suite ran 1,660
passed across73 steps/0 failed (19 seconds); documentation generated 482 blocks, 15 skipped,
482 passed/0 failed. The run began with normal cleanup and `fresh-artifacts`;
no zero-test target is used as acceptance evidence.

The assigned whole-book command ran from actual book cwd
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/book`:
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang/bin/lykn test --docs src --fence lisp`.
Ordinary environment had `DENO_DIR` and `XDG_CACHE_HOME` unset. Native exit was
0; raw output is `final-integration-book-doctest.raw`. It generated 178 files
and 431 blocks with 19 skipped, then reported 431 passed/0 failed. The freshly
rebuilt checkout binary SHA-256 before and after the whole-book run was
`0a78dfa9c84fddc3384ce187927940111259db402306a2e241ef399386bcc27a`. Source
remained clean at `14141fd4…` / `c00f75c…`; book remained clean at c29/tree
`9510c59625530834c21d5706a606db625a4985a0`. No tracked book content changed;
normal doctest generation used ignored `target` outputs.

The earlier first full `make check` attempt is retained separately in
`final-integration-make-check.raw`: exit 2 at rustfmt after release build and
Clippy, before product test targets. Its one formatting issue was fixed in the
clean-tree-preserving metadata repair above; this run is not counted as a
passing gate. The passing retry used the same exact final tree as the retained
eaf candidate and differed only in corrected commit-message metadata.

## Lease return and artifact inventory

All source, index, Git, build-output and book-doctest-output leases are returned
as of this record; there is no active mutable process. The sole independent
reviewer may now inspect the immutable final source ref and recorded raw
receipts. Artifacts written for this assignment are this execution record,
`final-integration-transport-diffs.raw`, `final-integration-make-check.raw`,
`final-integration-make-check-retry.raw`, and
`final-integration-book-doctest.raw`. The first raw diff capture was preserved
from initial intake under the narrowed review instruction; no duplicate archive
was created.

## Authorized upstream rebase and semantic-preparation revalidation

Revalidation addendum02 was read in full, together with full new source and book
`AGENTS.md`. Root-authorized local rebase landed the 13-commit task range on
rewritten release `ead939c33ea62130b8904e9223c8b297a69b937b`; native
range-diff from old8a9/backup141 to ead/current marks all 13 commits `=`.
Candidate `codex/cli-plugin-onboarding-integration-v2` is clean at
`3d8d9c9c1328a87090c00808fb78fc0ff086856f`, tree
`b27d6a0e0fe6be7f996791e3e0cd608fa65b5fc2`. The old141→new3d path delta is
exactly six files: `AGENTS.md`, CLI `compile.rs` and `main.rs`, new
`tests/native_semantic_preparation.rs`, language `analysis/mod.rs`, and CLI
guide. Rebased AGENTS exactly matches ead. Both old and new task ranges have
zero merge commits; ead is an ancestor of 3d. Canonical feature and v2 refs both
point to3d; recovery refs preserve old362/141/147. No remote action occurred.

The six-file delta shares only the CLI help line and guide prose with the task
range. Shared `prepare_source` now carries read/expand/resolve/validation/
classification/analysis for check, compile and d.ts. Analysis registers
constructors of inline exported types while keeping the type alias out of the
runtime namespace. The four new native semantic tests cover shared semantic
rejections without outputs, inline export emission/d.ts/runtime, raw/macro
controls, and dist. Current `cmd_check` uses `check_strict`; current help and
guide say source semantics. Existing per-expression strict/kernel JavaScript
preflight in test compilation remains independent of this native whole-unit
analysis. `TestCompiler::new` compiles its two helpers through native
`compile_source`; its bridge and generated-provider callers received fresh gate
coverage below. No conflict or product decision remained.

## Book alignment commit

On clean book c29/tree `9510c59625530834c21d5706a606db625a4985a0`, changed
only the CLI table row from `check    Check .lykn syntax` to
`check    Check .lykn source semantics`. The full commit message came from
`/private/tmp/lykn-arc06-book-semantic-check-message.txt`, with adjacent
Codex/Billo AI trailers. Book commit is
`2f2c1ac25bedd822791e69fdfad9dc752c987ec9`, tree
`a156b7c3b422a88021c0bf86e4bd9c7ab6af291a`; its one-path, one-line diff and
full body were inspected. Book worktree remains clean.

## Fresh post-rebase gates

At source3d, one unchanged `make check` exited 0 after normal clean/rebuild.
Raw output is `final-integration-rebased-make-check.raw`. It reports fresh
release build, dependency/cited-path checks, Clippy, formatting, syntax/lint,
Rust tests, normal Lykn suite and documentation tests passed. The new
`native_semantic_preparation` integration target ran all 4 tests/4 passed;
`test_compiler::tests::current_host_bridge_resolves_special_file_macro_paths`
ran and passed (1); source_module_imports ran 10/10; plugin_create 11/11;
plugins_add 15/15; plugins_package 1/1; plugins_package_dist 9/9;
scaffold_runway 2/2. The package/provider and native emitted paths therefore
ran through the current host. The normal Lykn suite reported 1,660 passed/0
failed; docs generated 482 blocks, 15 skips, 482 passed/0 failed. No standalone
docs repeat was run.

After the make build, candidate binary SHA-256 was
`2040d6171fd2aded926a434c40cc02bd1fc4c3d03892e59baa6005e3d543356d`. The
whole-book command ran once from the actual book checkout cwd at2f, with ordinary
`DENO_DIR` and `XDG_CACHE_HOME` unset, using the absolute 3d checkout-resident
binary and no copied binary or alternate cwd. Native exit 0; raw output is
`final-integration-rebased-book-doctest.raw`. It generated 178 files/431 blocks,
19 skipped, then 431 passed/0 failed. After the command the binary hash remained
`2040d6171fd2aded926a434c40cc02bd1fc4c3d03892e59baa6005e3d543356d`; source3d
and book2f worktrees remained clean.

`make build-mdbook` in the actual book cwd exited 0; raw output is
`final-integration-rebased-mdbook-build.raw`. It rendered HTML to
`book/html` and EPUB to `book/epub/Lykn.epub`. The generated HTML chapter
`book/html/part6/chapter30/4-lykn-cli.html` contains the exact updated row at
line 188; direct `unzip -p` of
`OEBPS/part6/chapter30/4-lykn-cli.html` in the EPUB contained the same row at
line 19. Native `unzip -t book/epub/Lykn.epub` exited 0 and ended
`No errors detected in compressed data of book/epub/Lykn.epub.` This confirms
archive integrity and the new table text in both formats. Existing native15
and reader/navigation evidence was retained without a broad repeat.

## Rebased lease return and raw evidence

All source/build and book one-line/index/Git/build/doctest leases are returned;
no mutable process is active. The independent reviewer may now run the
assigned selected16 proof on immutable source3d/book2f. New rebased raw logs are
`final-integration-rebased-make-check.raw`,
`final-integration-rebased-book-doctest.raw`, and
`final-integration-rebased-mdbook-build.raw`. Earlier pre-rebase logs and raw
receipts remain intact and are historical, not substitutes for these fresh
3d/2f observations.

## Current-release rebase validation (iteration03)

Per issued `final-integration-cc-prompt-iteration03.md`, this pass validates
only the root-rebased candidate and does not redo earlier intake or evidence.
Current source branch `codex/cli-plugin-onboarding-integration-v3` is clean at
`0c2ee50055362cc8ea813fac08f8d17dc544f051`, tree
`014dd5e2a11e358d7136bf4bde5a1fa1cd09259a`, based on release
`345cdfcd30edd6e26a16e7713780d64ab6df9433`. Native old3d→0c path comparison
was exactly four upstream files: `crates/lykn-lang/src/analysis/local_types.rs`,
`crates/lykn-lang/src/analysis/mod.rs`, `crates/lykn-lang/src/emitter/dts.rs`,
and `crates/lykn-cli/tests/native_semantic_preparation.rs`. Native range-diff
`ead..3d` vs `345..0c` retained all thirteen task patches with `=` entries.
The new ADT analysis tests exercise four local-type ownership/case controls;
the added native CLI test covers duplicate owner rejection before output. No
additional product overlap or decision was found.

One unchanged source `make check` at 0c exited 0, with normal cleanup/rebuild.
Full raw output: `final-integration-current-release-make-check.raw`. It included
the new `native_semantic_preparation` target 5/5; language unit tests 1,261/1,261,
including all four `analysis::local_types` tests; TestCompiler current-host
bridge 1/1; source_module_imports 10/10; plugin_create 11/11; plugins_add 15/15;
plugins_package 1/1; plugins_package_dist 9/9; scaffold_runway 2/2. Normal
Lykn corpus reported 1,660 passed/0 failed; docs generated 482 blocks with 15
skipped, 482 passed/0 failed. Build, Clippy, format, lint, and full check
footer passed. This is fresh evidence for source0c, not a relabeling of old3d.

The source checkout-resident `lang/bin/lykn` SHA-256 after the fresh build and
before book execution was
`54e04a2a291b39de99dcee2c03e52b0676e6c247e34d4bd34a9d581fa4ccc911`. The actual
whole-book command ran once from book cwd
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/book`
against unchanged book commit `2f2c1ac25bedd822791e69fdfad9dc752c987ec9`,
tree `a156b7c3b422a88021c0bf86e4bd9c7ab6af291a`, with ordinary
`DENO_DIR` and `XDG_CACHE_HOME` unset. It used the absolute fresh checkout
binary with no binary copy or cwd substitution. Native exit was 0; raw output
is `final-integration-current-release-book-doctest.raw`. It generated 178 files
and 431 blocks with 19 skipped; 431 passed/0 failed. Binary SHA-256 after the
book run remained `54e04a2a291b39de99dcee2c03e52b0676e6c247e34d4bd34a9d581fa4ccc911`.
Source0c and book2f worktrees remain clean.

With book2f unchanged, `make build-mdbook` exited 0. Raw output:
`final-integration-current-release-mdbook-build.raw`. It wrote normal HTML to
`book/html` and EPUB to `book/epub/Lykn.epub`. The current command table row
appears in `book/html/part6/chapter30/4-lykn-cli.html` line 188 and in the
extracted EPUB chapter `OEBPS/part6/chapter30/4-lykn-cli.html` line 19. Native
`unzip -t` exited 0; full output is
`final-integration-current-release-epub-integrity.raw` and ends with no errors
detected in compressed data. No book content or source code was edited in this
pass; normal generation wrote ignored outputs only. Earlier native15 and reader
proof remains unchanged and was not repeated.

All source build/test and book output/doctest leases are returned, with no
active mutable process. Root owns source Git/index/history; no Git mutation or
commit was made by this pass. Current raw logs added are
`final-integration-current-release-make-check.raw`,
`final-integration-current-release-book-doctest.raw`,
`final-integration-current-release-mdbook-build.raw`, and
`final-integration-current-release-epub-integrity.raw`. Previous evidence and
all earlier success/failure logs remain intact.

## Latest-base validation stopped at source gate (iteration04)

Current source v4 was clean before validation at
`156e382221818ea7db0d2230b4b0bcc5574cee22`, tree
`3621ab1da5add9154d4ab171aadaf81bf91cd85e`, based on release
`9e67f9800a15e6747977ea5ba83a0ae389d8a4cf`. Exact old0c→156 upstream paths
were dist.rs, new `tests/dist_live_outputs.rs`, and CLI guide; all thirteen task
patches remained `=` in native range-diff. New `dist_live_outputs` integration
target completed 4/4.

The one authorized unchanged current-base `make check` did not pass: native Make
exit 2. Its inner Rust test target exited 101 at
`tests/generated_name_hygiene.rs`, with 17 passed/1 failed. The failing test
was `actual_lyk_policy_and_test_preflight_use_exact_source_root_names`; its
normal JS-backed replay reported `stale build dir: target/lykn/build/ is older
than packages/ sources` and explained that the test import map would therefore
run stale JS. Full raw output is
`final-integration-latest-base-make-check.raw`. This exact stale-build finding
is retained for root/CDC triage; no rerun, source repair, or book-dependent gate
was performed. The make command had completed its fresh release build and
previous targets before the Rust failure, but that does not turn exit2 into a
passing check.

Source/book validation and output leases are returned. No current-base
whole-book doctest, mdBook render, or EPUB check ran; book remains at its prior
clean commit2f/treea156. No source or book edit/Git mutation was made. The only
new raw file for iteration04 is
`final-integration-latest-base-make-check.raw`; earlier gate evidence remains
unchanged. No mutable process is active.

## Bounded authored-JS freshness repair and current release validation — 2026-12-13

Root's bounded diagnosis compared the retained main freshness guard, copy
routine and failed replay. Actual macro-imports-deno.js source mtime1797220658
exceeded built1797211266 while native cmp returned0; compiler.js source/build
mtime1797204044 and native cmp also matched. These are root's observed input
receipts, not a later reconstructed prestate. The original156 full-gate RED
remains in its own raw; the new focused old-code RED below is explicitly
tool-receipt attestation without a standalone raw artifact.

Root-authorized iteration05 repaired only `crates/lykn-cli/src/dist.rs` and
`crates/lykn-cli/tests/dist_live_outputs.rs` on source v4. The new regression
`byte_identical_newer_authored_source_refreshes_cached_output` warm-builds via
the actual CLI, sets the cached output mtime to 2000-01-01 and the byte-identical
authored source mtime two seconds later, verifies those preconditions, then
requires a subsequent real build to refresh output mtime without changing bytes.
Before the implementation change, its exact selector
`cargo test -p lykn-cli --test dist_live_outputs byte_identical_newer_authored_source_refreshes_cached_output -- --exact`
ran one test and failed at the final `build_output.modified() >= source_modified`
assertion (0 passed, 1 failed; Cargo test exit 101). The initial build and
preconditions passed. This is the expected old-code RED.

The implementation now copies when source bytes differ **or** source mtime is
newer than target mtime, using the existing conservative `unwrap_or(true)`
metadata fallback pattern from Lykn source compilation. The existing
`authored_javascript_replaces_a_newer_cached_lykn_output` opposite-case test was
left unchanged. Commit `c5a460bc14e46037be8d88e5a5c6f69fa578d2d7`, tree
`9010476252ecd3d259c4012953c6e540749ee30d`, contains exactly those two paths.
The actual commit body was verified from the supplied full message file and has
adjacent `Co-authored-by: Codex` and `Co-authored-by: Billo AI` trailers.

Freshness validation ran in the prescribed order. Normal `make fresh-artifacts`
exited 0 and rebuilt the release CLI plus package build outputs. The locked,
all-features `dist_live_outputs` target exited 0 (5 passed, 0 failed), including
the new mtime regression and unchanged takeover control. The exact previously
failing generated-name hygiene test
`actual_lyk_policy_and_test_preflight_use_exact_source_root_names` exited 0
(1 passed, 0 failed). One unchanged full `make check` exited 0; its documentation
suite reported 482 passed/0 failed and the raw ended `All checks passed (build
+ lint + test)`.

After that pass, the actual sibling book checkout at commit
`2f2c1ac25bedd822791e69fdfad9dc752c987ec9`, tree
`a156b7c3b422a88021c0bf86e4bd9c7ab6af291a`, was tested from its own cwd with
`DENO_DIR` and `XDG_CACHE_HOME` unset and the absolute freshly rebuilt source
`lang/bin/lykn`. Whole-book `test --docs src --fence lisp` exited 0 (431 passed,
0 failed). The source binary SHA-256 was
`111c31f97f0b63303a51f2613d6ec77ff94fd2860c237bfb0453c7694202d9f8` both
before and after. Normal `make build-mdbook` exited 0; the row “Check .lykn
source semantics” appears in rendered HTML at line 188 and the EPUB chapter at
line 19. Native `unzip -t book/epub/Lykn.epub` exited 0 and reported no errors
in compressed data. Book source stayed unchanged; normal ignored render/doctest
outputs were generated. Source and book worktrees were clean after their runs.
All source/build/test/book-output leases were returned before this record append;
no mutable process remained.

Distinct iteration05 raw inventory:

- `final-integration-freshness-make-fresh-artifacts.raw`
- `final-integration-freshness-dist-live-outputs.raw`
- `final-integration-freshness-generated-name-hygiene.raw`
- `final-integration-freshness-make-check.raw`
- `final-integration-freshness-book-doctest.raw`
- `final-integration-freshness-mdbook-build.raw`
- `final-integration-freshness-epub-integrity.raw`

The original one-test RED has no standalone raw file; its exact native command
and observed assertion failure are recorded above from the tool receipt. The
selector was not run a second time against old code.

## Moving-release v6 local validation — 2026-12-14

Per iteration06, the immutable source input was branch
`codex/cli-plugin-onboarding-integration-v6` at
`7dcd8a74d322041a51e4a4eab07d8a7b7360f912`, tree
`8773904f85f5e4819c37709f0660b70dd1c31f6e`, with `ba2c6d8d6760b7caae99bdbf82f8a04bbb8ec7f7` verified as ancestor. The book stayed at `2f2c1ac25bedd822791e69fdfad9dc752c987ec9`, tree `a156b7c3b422a88021c0bf86e4bd9c7ab6af291a`. Source and book were clean before the gate. C5 remains the last accepted local input before this pass; v5/72 was not validated. No source, book, index, or Git history was changed in this pass.

The single unchanged `make check` raw ended with
`All checks passed (build + lint + test)`; its numeric native exit was not
captured in the agent's tool transcript. Normal Lykn/JS corpus: 1,661 passed,
0 failed (76 steps); generated docs: 482 passed, 0 failed. Current affected
suite populations observed in this raw include `dist_live_outputs` 5/5,
`generated_name_hygiene` 18/18, `native_semantic_preparation` 5/5,
`compile_validation_parity` 3/3, `semantic_roles` 62/62, `plugin_create` 11/11,
`plugins_add` 15/15, `plugins_package` 1/1, `plugins_package_dist` 9/9, and
`source_module_imports` 10/10. These are current run denominators, not copied
from C5. No claim is made that interactive/network examples ran.

The freshly rebuilt source-resident `lang/bin/lykn` SHA-256 before and after
whole-book testing was
`1f76d7c29025a20819c1a5e47f326ce38759f83ebff3657229825ef8ca552a8c`. From the
actual sibling book cwd, with `DENO_DIR` and `XDG_CACHE_HOME` unset, the absolute
binary ran `test --docs src --fence lisp` once and its raw reports 431/431
blocks passed, with 178 files and 19 skipped; its numeric native exit was not
captured in the agent's tool transcript. Normal `make build-mdbook` raw shows
the EPUB and HTML render completed; its numeric native exit was not captured.
The current “Check .lykn source semantics” row appears in rendered HTML at line
188 and in the EPUB chapter at line 19. Native `unzip -t book/epub/Lykn.epub`
exited 0 and reported no errors in compressed data. The book worktree remained
clean; normal ignored doctest/render outputs were generated.

Iteration06 raw inventory:

- `final-integration-moving-release-make-check.raw`
- `final-integration-moving-release-book-doctest.raw`
- `final-integration-moving-release-mdbook-build.raw`
- `final-integration-moving-release-epub-integrity.raw`

All source/build/test/book-output leases were returned after these commands;
no mutable process remained. Root retains source Git/index and owns Ubuntu and
final target reconciliation. This local pass does not close the Linux,
canonical, release, or human acceptance boundaries.

### Original command and completion receipts

Original make gate command: `make check` from cwd `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang`, with no explicit environment override, stdout/stderr redirected to `final-integration-moving-release-make-check.raw` (exec session 86017). Original book command: `env -u DENO_DIR -u XDG_CACHE_HOME /Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang/bin/lykn test --docs src --fence lisp` from cwd `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/book`, stdout/stderr redirected to `final-integration-moving-release-book-doctest.raw` (exec session 58434). Original render command: `make build-mdbook` from that book cwd, stdout/stderr redirected to `final-integration-moving-release-mdbook-build.raw` (exec session 50739). The final `write_stdin` calls for these three sessions exposed only stdout in this agent transcript, so their numeric native exit codes are unavailable here. The raw success footers remain evidence of output; they are not substituted for exit receipts. None of the three commands was rerun.

Original archive command: `unzip -t book/epub/Lykn.epub` from the book cwd, stdout/stderr redirected to `final-integration-moving-release-epub-integrity.raw`. Its original direct `exec_command` receipt records `exit_code: 0`.

### Root publication and final platform disposition

Root reports authorized ordinary first push of witness
e583bcb7bb552f95cc0ec525aa62d928c611a681 to
`codex/cli-plugin-onboarding-linux-witness-v3`, native0, with no force or
release/book push. Its parent is exact7d and only the44-line witness workflow
differs. Actual [run49233551524 attempt1](https://github.com/lykn-lang/lykn/actions/runs/49233551524)
succeeded (07:14:41Z–07:18:07Z,2026-12-14), one job151462911685;
root's native watch completed0. The sole verifier independently read complete
official archive/structured metadata, exact-product guard, fixed tools,
Rust109/259/1275, corpus1661/76/docs482, packaging and tracked-clean results.
[Final technical PASS](initial-batch-composition-review.md#final-exact-product-platform-disposition--pass)
records exact durable hashes and recommends28 technical closures at7d/book2f.
This does not invent missing Mac completion scalars or accept a future tree;
root owns final target reconciliation/local FF and human acceptance stays open.

## Local integration delivery

2026-12-14: root's final live preflight found source GitHub/releaseba2 and
bookorigin/mainEE unchanged, with both local targets clean. Native FF-only
operations each exited0: source release/0.6.x ba2→
7dcd8a74d322041a51e4a4eab07d8a7b7360f912/tree8773904f85f5e4819c37709f0660b70dd1c31f6e,
bookmainEE→2f2c1ac25bedd822791e69fdfad9dc752c987ec9/treea156b7c3b422a88021c0bf86e4bd9c7ab6af291a.
The source receives14 task commits and no witness workflow; its product tree
is exactly the reviewed current Ubuntu input. No new full gate is implied by
an identical-tree FF. No remote release/book push or publication occurred.
Root is preparing normal release-checkout fresh artifacts and ordinary UAT
smoke in the new empty `/private/tmp/lykn-cli-plugins-uat.03Vlrn`; those outcomes
are pending and will use its actual source-resident release binary. Earlier
review workspace/bin and human acceptance remain unchanged.

## Release build and ordinary UAT handoff

2026-12-14: root completed normal `make fresh-artifacts` in the actual release
checkout `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`; original session88659
returned native0. Source HEAD/tree stayed exact7d/877, tracked-clean before and
after. The resulting resident `bin/lykn` SHA256 is
`77dcdc2576e73918fd132324984bd8abdcfeead76f62547915f3904a9fb44706`,
unchanged before/after smoke. This is a separate build in the release checkout;
its hash differs from the task-checkout binary and no byte-identity is claimed.
Normal source resources and checkout ancestry stay intact; no global install.
[Fresh-artifacts raw](final-integration-release-fresh-artifacts.raw) SHA256:
`d175aef8518ddb4e75e9cf2b37ee1f8fab3fcb15319e0842674c7fb9007ce97c`.

Root used that explicit absolute release binary in NEW workspace
`/private/tmp/lykn-cli-plugins-uat.03Vlrn`. All12 ordinary commands returned
actual native0, including original online-add session84248's final poll0.
The separate `public-consumer` previewed/installed immutable public
`jsr:@lykn/plugin-fixture@0.1.0`, repeated offline and invoked `Hello, Ada!`.
Sibling generated `test-plugin` built normally, passed its4 tests/0 failed,
dist-staged, was added to that same consumer and invoked `test-plugin: Hello,
Ada!`; plugin list shows both. [UAT raw](final-integration-release-uat.raw)
SHA256 `a842ac8a89c36e467f86091450370eec83e094b7e2561340cf245da8835c6309`.
CDC read the complete raw and generated consumer project.json: exact JSR
dependency and both registrations are present, with package versus local
provider kinds, scoped asset grants and local `buildPolicy:"existing"`.
Root attests those records were automatically written, with no manual host JSON.
This is ordinary warm/public smoke, not a new cold-registry/integrity repeat.

Literal command receipt (root attestation, each original native exit0): every
row uses `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/bin/lykn` as executable.
`UAT` below abbreviates only the cwd prefix
`/private/tmp/lykn-cli-plugins-uat.03Vlrn`; it is not a script variable.

| # | Actual cwd | Literal arguments |
|---|---|---|
|1|UAT|`new public-consumer --path /private/tmp/lykn-cli-plugins-uat.03Vlrn`|
|2|UAT/public-consumer|`plugin add jsr:@lykn/plugin-fixture@0.1.0 --dependency plugin-fixture --as fixture-tool --dry-run`|
|3|UAT/public-consumer|`plugin add jsr:@lykn/plugin-fixture@0.1.0 --dependency plugin-fixture --as fixture-tool`|
|4|UAT/public-consumer|`plugin add jsr:@lykn/plugin-fixture@0.1.0 --dependency plugin-fixture --as fixture-tool --offline`|
|5|UAT/public-consumer|`fixture-tool Ada`|
|6|UAT/public-consumer|`plugin create test-plugin --path ..`|
|7|UAT/test-plugin|`build`|
|8|UAT/test-plugin|`test`|
|9|UAT/test-plugin|`dist`|
|10|UAT/public-consumer|`plugin add ../test-plugin`|
|11|UAT/public-consumer|`test-plugin test-command Ada`|
|12|UAT/public-consumer|`plugin list`|

P08-15 is now technically done, project8done13open; children40/40 and
Arc06's7done2open remain. Prior exact-product independent process/platform
proof supplies full negative/override/repeat criteria; this smoke establishes
usable release-checkout delivery. Source7d/bookmain2f remain clean and unchanged;
no release/book publication occurred. The local book preview uses main2f at
port3188 (root-owned `make serve PORT=3188`, session81811,
`/private/tmp/lykn-cli-plugins-book-preview.log`). Initial browser navigation
after a cached old-help page returned connection-refused; no fresh IAB PASS is
claimed. Root is checking local binding/readiness, separate from the completed
normal HTML/EPUB build and CLI delivery. Hands-on CLI UAT is ready, while
Arc06 A06-08/09 and P08-11 remain OPEN.

### Live preview recovery — verified

Root resolved the earlier connection refusal: Make's default server listened
only on IPv6 `::1`. It stopped its own mdBook PID40905 with INT; session81811's
native2 is intentional server shutdown, not a build failure. The earlier log
is preserved at `/private/tmp/lykn-cli-plugins-book-preview-ipv6.log`.
From unchanged bookmain2f, root restarted the existing pipeline with literal
`mdbook serve --hostname 127.0.0.1 --port 3188 --dest-dir book`
(live session12770/PID55759). Host-network curl returned HTTP200.

Root's fresh visible IAB tab verified the live “Check .lykn source semantics”
row, existing-JSR preview/add/offline recipe, installer-generated JSON wording
and provider/local-add sections. The tab was marked deliverable and browser
activity completed. The [local book preview](http://127.0.0.1:3188/) is ready
for hands-on UAT. This resolves the preview readiness qualification above;
it adds no source/book change, criterion or acceptance beyond the recorded
technical delivery. Rolling/human A06-08/09 and P08-11 remain OPEN.

## Book publication and source publication check

2026-12-14: Duncan explicitly requested pushing the book and asked whether all
Lykn code had reached GitHub release/0.6.x. Root fetched both remotes and found
the clean book main three commits ahead of origin/main, with no divergence.
The normal push of exact `2f2c1ac25bedd822791e69fdfad9dc752c987ec9` to
`cnbbooks/lykn` main exited0, advancing ee850eab to2f. Subsequent ls-remote
confirmed exact2f and local/origin main comparison was0/0.

[Book publication run49308447248](https://github.com/cnbbooks/lykn/actions/runs/49308447248)
completed successfully at exact2f: build, rolling latest EPUB update and Pages
deployment all succeeded; the tagged-release step was correctly skipped.
Root's native `gh run watch --exit-status` completion was0. The saved
[structured publication receipt](book-publication-49308447248.json) preserves
the actual job/step results. The public chapter returned HTTP200 and contained
the updated source-semantics help row, actual JSR plugin-add commands and the
installer-generated JSON explanation. No additional book edit or test rerun
was needed for these already accepted three commits.

Source publication was NOT already complete. The verified live GitHub
release/0.6.x head was `fede5999b6b40bc4e35637e7edf95ae759445345`, while the
clean local release remained accepted `7dcd8a74d322041a51e4a4eab07d8a7b7360f912`.
The immutable comparison showed fourteen local-only and twelve remote-only
commits. Native `git cherry -v fede5999 7dcd8a74` marked all fourteen local
plugin/cache-fix patches `+`, not patch-equivalent remote copies; the incoming
twelve commits are the other workstream's HTMX changes. The plugin code is
available on its existing CI witness branch, but has not reached GitHub's
release branch. This turn did not rebase or push source: that remaining
catch-up/promotion is reported explicitly rather than implied by book delivery.
Acceptance counts, rolling UAT, project human acceptance and the separate DWRT
finding are unchanged.

## Source-promotion v7 local validation — 2026-12-14

This single local pass validated source branch `codex/cli-plugin-onboarding-integration-v7` at `e974f7c21fa8a9df8ea6874197ae9646b6127103`, tree `18cbe672c5f0b0ac7642a4ffc8e85f0a289597b1`, based on exact immutable `fede5999b6b40bc4e35637e7edf95ae759445345`; all14 task patches remain ordered `=`. The sibling published book stayed at `2f2c1ac25bedd822791e69fdfad9dc752c987ec9`, tree `a156b7c3b422a88021c0bf86e4bd9c7ab6af291a`. Neither source nor book was edited. Prior iteration06 exit-receipt limitations remain historical and are not retroactively replaced by this pass.

The unchanged full gate command was `make check`, cwd `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang`, no explicit environment overrides, stdout/stderr to `final-integration-promotion-make-check.raw`. Native session started with ID 52176 and completed with exit code 0. Current normal Lykn/JS corpus was 1,662 passed/0 failed (76 steps); docs were 482 passed/0 failed; raw ends `All checks passed (build + lint + test)`. The full gate built `@lykn/htmx` into `target/lykn/build/htmx/`; `test/htmx/cold-import_test.lykn` was compiled and its cold-import test ran 1/1 and passed.

Fresh checkout-resident `lang/bin/lykn` SHA-256 before and after book testing was `1f76d7c29025a20819c1a5e47f326ce38759f83ebff3657229825ef8ca552a8c`. From the actual book cwd `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/book`, with `DENO_DIR` and `XDG_CACHE_HOME` unset, the command was `env -u DENO_DIR -u XDG_CACHE_HOME /Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang/bin/lykn test --docs src --fence lisp`; stdout/stderr went to `final-integration-promotion-book-doctest.raw`. Native session started with ID 49386 and completed with exit code 0. The observed population was 178 generated test files, 431 blocks, 19 skipped, 431 passed, 0 failed. Book remained at its published 2f identity. No render or republication was run.

Iteration07 raw inventory:

- `final-integration-promotion-make-check.raw`
- `final-integration-promotion-book-doctest.raw`

Both original start and final completion result objects were retained before display; each final native result records `exit_code: 0`. The BUILD/TEST/book-doctest output leases were returned before this append. Root retains Git/index, source promotion, push, CI monitoring, and final target reconciliation.

## Source release promotion and normal CI

2026-12-14, under the user's explicit source-promotion authorization: root
reconciled clean canonical local release7d by rebasing its14 unpublished task
commits onto unchanged verified GitHub base
fede5999b6b40bc4e35637e7edf95ae759445345. Canonical result is
a6db990f0c0aff52c24b901abec7a4b07e46c0db/tree
18cbe672c5f0b0ac7642a4ffc8e85f0a289597b1. Native tree diff to validated
e974f7c21fa8a9df8ea6874197ae9646b6127103 exited0; all14 ordered patches
remain `=`, task merge count0 and tracked state clean. Changed commit IDs
therefore retain the exact tested product tree. Recovery refs remain; no
force push or published-history rewrite was used.

Root's normal push `github <full a6db SHA>:release/0.6.x` exited0, advancing
fede→a6db. Initial Actions discovery returned an empty list during queue lag;
the actual normal [release run49334924259](https://github.com/lykn-lang/lykn/actions/runs/49334924259)
then appeared as a push run at exacta6db and is in progress. Existing six jobs
are build/lint, tests, docs, Rust integration including ignored tests,
bundle-size and publishing tests. Their actual completion remains pending;
no six-green claim or new witness is inferred. Bookmain2f's successful public
Pages/EPUB deployment remains separately recorded. Technical acceptance40/40,
arc7done2open/project8done13open and human-open endpoints are unchanged.

### First normal release run — failed fixture boundary

Actual run49334924259 completed FAILURE: lint, documentation and bundle-size
pass; main tests, Layer2 Rust integration and publishing tests fail. Official
[archive](source-promotion-49334924259.zip) SHA256
`5cd821ccddb0c0abeb140bb6f6e302d2babdac1bb2464e81c188ad59996ef3b0`
and [structured metadata](source-promotion-49334924259.json) SHA256
`9b10eb71c77a8db92934e536a74dccc1ea5b2e3cf50d13ac5d697e553cc8d05d`
preserve complete original evidence at exacta6db,16:27:17Z–16:29:22Z.
Root/CDC/sole independently read actual failed job tails and exact helpers.

Main/publishing `plugins_add` have14 pass/1 fail: all4 generated-provider tests
passed, but actual ANSI escapes split the plain-text receipt assertion at
line87. Layer2 has13 pass/2 fail: same ANSI failure plus offline-precondition
spawn atline51, Linux code26/ETXTBSY. Actual ANSI is proved; the inherited
FORCE_COLOR value was not measured in those logs. Unix external-copy process
and child NO_COLOR1/removeFORCE_COLOR are already proven neighbouring fixture
patterns in plugin_create.rs; plugins_add lacks both. No product semantic
failure is evidenced. [Bounded08](final-integration-cc-prompt-iteration08.md)
authorizes only its new/run/run_with_env methods, preserving all15 assertions,
cold/cache isolation and parallel/default six-job CI.

Before08, root fetched unchanged GitHuba6db and synchronized the clean taskv7
e974→a6db using a native zero-commit rebase; tree18cb unchanged. Root grants
one-path authoring after narrow ack, retains network/final reconciliation and
requires actual focused15 under inherited FORCE_COLOR1, sole fixture review,
then authorized normal release push/full six-job CI. No new witness, product/
workflow/book edit, retry/sleep/serialization or acceptance-budget reset.
Core feature/book delivery remains accepted; fixture repair/current normal
CI remains outstanding before pure hands-on UAT. Human gates stay OPEN.

## Plugin-add fixture isolation repair — 2026-12-14

Root synchronized the clean v7 task branch to published GitHub source
`a6db990f0c0aff52c24b901abec7a4b07e46c0db`, tree
`18cbe672c5f0b0ac7642a4ffc8e85f0a289597b1`; that source tree matched the
locally validated v7 tree. The bounded repair changes only
`crates/lykn-cli/tests/plugins_add.rs`. In `Fixture::new`, Unix now copies the
built executable with external `cp`, null stdin, captured output and existing
`success(&copy)` status handling, with the adjacent fixture's ETXTBSY comment;
non-Unix keeps the `fs::copy` fallback. Both child helpers set `NO_COLOR=1` and
remove `FORCE_COLOR`, while preserving fixture-specific environment values,
DENO_DIR and plugin-context handling. All15 test bodies and assertions,
including the exact generated-provider `ok | 4 passed | 0 failed` assertion,
remain unchanged; test parallelism and cold-cache isolation remain intact.

Commit `fc7b5277f0467d64f69f670f91fac3276b95eece`, tree
`0e9ab400f83f4e106d3e1f20b5690456e650c8e2`, contains only that named test path.
The actual commit body was verified against the supplied message file and has
adjacent Codex and Billo AI co-author trailers.

The one focused forced-color run was
`env FORCE_COLOR=1 cargo test --locked --all-features -p lykn-cli --test plugins_add -- --nocapture`
from cwd `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang`, with stdout/stderr redirected to `final-integration-fixture-plugins-add.raw`. Its original native exec start result had session ID 74780; the retained original final poll result records `exit_code: 0`. Raw population: 15 selected, 15 passed, 0 failed, 0 ignored, 0 filtered. The actual normal release-CI failure archive/result remains preserved and unchanged; this focused local result is not a replacement normal-CI disposition. No full gate, book test/render, remote CI, push or source/product change was performed by CC.

Iteration08 raw inventory: `final-integration-fixture-plugins-add.raw`.

### Fixture review, normal FF push and replacement CI

Sole independent review accepts exactfc7's one-file17-insertion fixture delta:
all15 test bodies/strict assertions retained, no product difference outside the
test path, parent/body/trailers checked. Author forced-colour15/native0 plus
own original workflow1/offline1 under FORCE_COLOR1 each native0/14 filtered
support local fixture readiness; replacement Linux parallel CI remains decisive.
All source/Git/build/test leases were returned before root transport.

Root fetched and verified GitHub/canonicala6db clean/unchanged, then normal
local FF a6db→fc7 and ordinary push of full
fc7b5277f0467d64f69f670f91fac3276b95eece to GitHub release/0.6.x each exited0.
No force/history rewrite or workflow/product edit. Initial replacement Actions
discovery again returned empty during queue lag, then actual
[normal run49337164376](https://github.com/lykn-lang/lykn/actions/runs/49337164376)
appeared at exactfc7, IN PROGRESS (root watch session22836). The first failed
run remains failed3/6, and no replacement six-green claim is made yet.

### Replacement normal release CI — success6/6

Actual [run49337164376](https://github.com/lykn-lang/lykn/actions/runs/49337164376)
completed SUCCESS at exactfc7b5277f0467d64f69f670f91fac3276b95eece.
Created16:37:27Z, last job completed16:40:15Z/metadata updated16:40:16Z on
2026-12-14. Root's original watch session22836 completed native0 and fresh
GitHub fetch still reported exactfc7. All six normal jobs conclude success:

| Job | Actual job ID | Result |
|---|---|---|
|Lint|151822005115|success|
|Rust + JS + Lykn tests|151822005846|success|
|Documentation tests|151822005705|success|
|Layer2 Rust integration, including ignored tests|151822005558|success|
|Bundle-size check|151822005653|success|
|Publishing pipeline tests|151822005806|success|

Complete [official archive](source-promotion-49337164376.zip) SHA256
`eb9b4fe384c603c220cb3856f19d62da4dd5d21107b393e1f78dc4aa70edb367`;
[structured metadata](source-promotion-49337164376.json) SHA256
`29dca6d00428a77acbca956eec04dcdceb5a2b57972488e077c6955efbe970bf`.
Root/CDC read the actual completed metadata and target/tail output: plugins_add
15/0/0ignored/0filtered in ALL THREE previously failed jobs, including both
original failure selectors. Main job reaches1662 passed/76 steps/0 failed and
482 docs/0 failed; separate doc job also482/0. Publishing pipeline reaches
its success footer. This is actual unchanged normal Linux parallel execution,
not an assumed outcome from local forced-colour controls or step status alone.
The sole final same-record disposition retains independent evidence review.

The original run49334924259 remains failed3/6 with complete evidence; bounded
17-line fixture correction and its native local receipts remain attributed.
No assertion, product logic, workflow/tool/permission, test-thread count or
book content changed to obtain green CI. Source promotion is complete atfc7;
bookmain2f's public Pages/EPUB success remains separate. No new package/tagged
release publication is implied by publishing tests. Technical children40/40,
arc7done2open/project8done13open remain; rolling A06-08/09, human P08-11 and
separate DWRT stay OPEN. No further source/test/render action is required for
this completed promotion; hands-on UAT remains Duncan's next decision.
