# M2 release integration · 2026-12-23

After [private acceptance](closing-report.md) the Operator authorized
fast-forward, validation, ordinary push and hosted success for release/0.6.x
at 6f2774dd and Book main at d305b49. Autonomous Mode uses OpenAI Luna 6
High CC for Book verification, separate Sol 6.1 High CDC for independent
replay, and the coordinator for Git, combined gates and planning. GitHub
runs compiler CI and Book Pages with the rolling latest EPUB. No versioned
release, package publication or planning push. M3 begins after both passes.

Read this record, both AGENTS.md files, the [verification](slice02-composition-and-teaching/cdc-verification.md)
and [replay](slice02-composition-and-teaching/replay.md) in full before
testing. Verify local heads. CC works from book at d305b49, checks the
Book tooling, builds HTML and EPUB and checks the five exact lesson
blocks and surrounding changes. Existing build commands may use their
normal inputs. CDC independently tests the integrated compiler in
lang/.worktrees/0.6.x against both native modes, current JS and staged
bindings, including invalidation and absent proof. Use isolated scratch
in target/promote-m2/cc or cdc respectively. Keep direct commands,
failures, counts, paths and written verdicts. Leave source untouched.
The coordinator owns make check, local publishing, browser and full
Book sweep from the compiler root. Planning stays on lang/.worktrees/planning.

Use Lykn for all authored helpers, scripts, orchestration, validators,
evidence processing, JSON and command construction. No Python execution
is permitted. No Ruby, Fennel, hand-written JavaScript tooling or other
substitute. Use shell only for direct invocations and simple filesystem
lifecycle. Ordinary product code and tests keep their existing languages.
Observe AGENTS.md, the collaboration framework and relevant guides.
Keep failed attempts. No Git writes, network, licence changes, Node,
npm or new dependencies by delegated contributors.

## Local checks

Both requested commits descended directly from the fetched heads.
Compiler release moved from c73f176c to 6f2774dd in two commits and Book
main from e95e09c to d305b49 in one. No merge commit or rebase. The
reviewed 24 compiler files and four chapters matched before testing.

- Full check passed including formatting, lint, cited paths, Rust unit
  groups 123, 297 and 1,482, integration tests, 1,960 JS and Lykn tests
  with 121 steps and 500 documentation examples with 17 skips.
- The publishing pipeline and fresh dist passed. The pre-existing dist
  still contained M1 before the rebuild. All three JS entries emitted the
  same 2,060-byte counter and rejected a missing arm, wrong boolean and
  incompatible application. Both native modes printed paid and zero.
  The valid declaration client ran and the negative one had six errors.
- With Deno 2.7.7, the ordinary and optional bundles measured 114,682
  and 126,182 gzip bytes. The ordinary budget remains 114,688.
- Book tooling passed 15 tests, built HTML and EPUB and reproduced all
  five lesson blocks. Running the release compiler from its project
  directory with the Book source path passed 542 examples with 36 skips.

## Independent and hosted results

Independent review reproduced 367 observations, including 17 trust and
order checks and 36 lesson and declaration checks. Six observations
reproduced the same known ordinary foreign open-match limit, with no
new discrepancy. CC and CDC recorded the initial Deno invocation and
preparer errors. The first post-push query returned empty before the
runs registered. Both pushes used ordinary explicit refspecs.

- [Compiler CI](https://github.com/lykn-lang/lykn/actions/runs/51459904110)
  passed all six jobs at `6f2774dd9334347ab28066280d5d21c33db54060`.
- [Book CI](https://github.com/cnbbooks/lykn/actions/runs/51459910145)
  passed build and deployment at `d305b49d180c4ef7d92fba5df90a664e5514e248`.
  The action deprecation annotation remains. The
  [live lesson](https://cnbbooks.github.io/lykn/part3/chapter16/6-module-design.html#a-verified-helper)
  and the rolling EPUB matched all five blocks and the cost markers.
  Asset 931000164 passed ZIP integrity. GitHub's asset digest matched
  SHA-256 `8e83a96be04a5d6ad19ba93256eb5a8432e7931b59aeccf69cc0f567d5e6f975`.

[Receipts](artifacts/promotion.tar.gz) SHA-256
`ce60ee74d76b93d19e31134a6304f59b74fe117ebbd9e58ab4ee9ce796397c7d`.
The archive excludes the EPUB binary. Inspect cc/book-report.md,
cdc/promote-report.md, lead/*-result.json and live/verified.log.
The Operator's subsequent clarification about rebuilding in-progress
libraries is recorded in [M3](../arc19-module-compatibility/arc-plan.md).
