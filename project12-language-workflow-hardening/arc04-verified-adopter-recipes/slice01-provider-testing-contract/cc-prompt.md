# CC assignment — Project12 Arc04 S01 provider testing contract

Initial assignment,2026-12-17. Read this on disk; preserve once issued.
Project-relative path:
arc04-verified-adopter-recipes/slice01-provider-testing-contract/cc-prompt.md

## 1. Role, outcome and two-phase ownership

You are the Operator-selected OpenAI gpt-6-luna/high CC, fresh fork-none.
CDC /root/p12_arc01_cdc is gpt-6.1-sol/high and independently reviews you.
Duncan explicitly authorized the whole Arc04 with paired Book and per-slice
sync/push/CI/publication; unchanged choices need no new user confirmation.
Your slice delivers a verified generated-provider compatibility/lock lesson,
not a version bump or a new runtime feature. Source readiness already proves
the existing testing0.5.2/four-test contract works. Challenge contrary evidence.

SOURCE=/private/tmp/lykn-p12-a03-source, branch codex/p12-a03-source,
HEAD4bd75e45b7dea4abb7a06ebde0183b8b158ac8c7.
BOOK=/private/tmp/lykn-p12-a03-book, branch codex/p12-a03-book,
HEAD51ae10d9b8454d318ef01663be4bca8c68844326.
PLAN=/private/tmp/lykn-p12-a03-planning-sync01, branch codex/p12-a03-planning-sync01.
Project=project12-language-workflow-hardening;
SLICE=arc04-verified-adopter-recipes/slice01-provider-testing-contract.
Old worktree names are intentional reusable task homes. Never use another tree
or mutate shared canonical planning/Bookmain/release homes to bypass a problem.

PHASE1: inspect clean actual HEAD/status; load the complete manifest below,
recover every truncation and write concise actual coverage plus SOURCE-CITED
contract readback to PLAN/Project/SLICE/artifacts/cc-evidence.md. Text extents
and required-data observations are separate. No helpers/build/tests/renders,
source/Book edits or index changes in this phase. Return READY to CDC. CDC
reviews your actual readback against source and commits a pre-edit release.
Only that internal release starts PHASE2; no additional Operator question.

PHASE2: you exclusively own SOURCE/BOOK edits/indexes/builds/ignored outputs
until explicit stable yield; serialize all installs/generation/scanners. CDC
owns planning Git, ledger, verification, retrospective and integration; you may
update only cc-evidence.md and actual closing-report.md there, without planning
Git mutation. No concurrent actor runs product checks. Max5 real refinements,
all initial/numbered prompts/failures retained; do not overwrite an issued prompt.

## 2. Required-reading manifest, before dependent work

Resolve installed skills through current catalog. Categories below are binding;
a bare required filename means FULL content. Source references mean SOURCE at
the pinned commit, never the planning branch. Parent authority supersedes only
historical no-implementation/no-push statements within this authorized arc.

Required-full in order:
- Both product AGENTS.md; this prompt; slice-plan.md and ledger.md; Arc04
  arc-plan.md/ledger.md; Project12 ledger.md.
- SOURCE skills/lykn/SKILL.md, docs/philosophy.md, docs/guides/09-anti-patterns.md.
- SOURCE crates/lykn-cli/bundled/plugin-create/README.md and seven templates:
  project.json, package-deno.json, package-mod.lykn.tmpl,
  package-cli.lykn.tmpl, mod_test.lykn.tmpl, README.md, gitignore (under
  crates/lykn-cli/bundled/plugin-create/packages/plugin-create/templates/).
- SOURCE examples/plugins/create-consumer/README.md and project.json;
  test-compile.lykn and test-resolve.lykn under crates/lykn-cli/src/.
- BOOK src/part6/chapter29/7-running-tests.md, book.toml; Makefile1–78.
- Installed collaboration-framework/project-management/engineering-methods/
  work-verification/testing/code-review/agent-coordination/methodology-stewardship/
  rust-guidelines/javascript-deno-guidelines entrypoints. Follow their relevant
  routed guidance below, keeping project philosophy above generic runtime defaults.

Required-section (complete indicated sections and necessary definitions):
- Project plan Active Arc04 authority; Outcome and authority through
  Verification, integration and exit criteria. Other arc timelines reference-only.
- Assessment/design: Intake assessment DX08 row, Provider failure excerpt/clean
  controls, Design direction provider-pin/teaching rows. Original intake README
  DX08 and handoff Boundaries and evidence; original @std/path failure is NOT
  four failed tests. S01 slice-plan readiness is the exact current interpretation.
- SOURCE docs/guides/15-lykn-cli.md ID-00 plugin create;16-testing.md ID-01,
  ID-02, ID-11–15. BOOK chapter30/4-lykn-cli.md Add an existing plugin through
  the end of Share only when you mean to (231–683 at baseline); preserve the
  current ordinary/local-v2 capability story. Do not import old v1 examples as
  newer installer semantics.
- SOURCE crates/lykn-cli/src/plugins/scaffold.rs1–240 (embedded README,
  scopes/owner/partial failure); crates/lykn-cli/tests/plugin_create.rs
  Fixture/helpers1–212 and COMPLETE
  core_created_dist_relocates_and_runs_through_public_package_link1224–1490.
  SOURCE crates/lykn-cli/src/command_host/native/test.rs120–190,430–545;
  crates/lykn-cli/src/test_compiler.rs production section1–180;
  packages/lang/macro-imports-deno.js complete findProjectImports,
  _getMacroCacheDir, resolveRegistryMacroSource and resolveImportMacrosSpecifier
  definitions; crates/lykn-lang/src/expander/pass0.rs171–335/447–625 where native
  preflight resolves external macros. Inspect necessary definitions/dependencies.
- Installed PM guides README+01/02/03/04/05 (including iteration preservation);
  engineering01 Notes/roles/shared invariants, Two-Contributor and Autonomous/
  transitions; FULL07 prompt/intake; verification01/02/03/05; testing01/03;
  review01; coordination02; stewardship01. Rust CLItesting34–38; generic Rust
  error/API chapters are conditional only if a substantive Rust change is later
  separately assigned. No such change is currently allowed.
- SOURCE Makefile fresh-artifacts/check/test/test-publishing/citation targets;
  publishing_dry_run.rs npm_dry_run_produces_expected_file_list and its
  npm_available; publishing_real_packages.rs real_packages_dry_run_npm and its
  availability function. These conditional npm bodies MUST remain UNRUN locally.

Required-data:
- Actual source/Book branch/HEAD/status must match pins, with no index/foreign
  mutation. Query exact template testing/testing-prefix pin and four names.
- Inspect baseline real provider project.json/deno.lock in
  /private/tmp/lykn-p12-a04-readiness01/p12-provider, and SOURCE
  target/p12-a04/s01/readiness01/{test01.log,test-frozen01.log,provider-route01.log}.
  Read actual consumed macro-cache deno.json/mod.lykn/macros.js at
  .../readiness01/xdg-cache/lykn/macros/jsr_@lykn_testing@0.5.2/ and the
  slice-plan's exact primary-source hashes. This is an immutable author witness,
  not permission to edit that prior evidence or inherit its acceptance.
- Phase2 derive your OWN provider runtime lock specifiers/jsr/workspace fields,
  selected macro-cache identities, four names/counts, current embedded bytes,
  actual fence populations/exclusions and generated metadata. Native direct
  reads/CLI fields or Lykn JSON logic only; no --jq/JS/Python transformations.

Conditional: if any newly needed binding document/API is missing/conflicting,
stop dependent work and report exact gap; no new investigation/audit is assigned.
Reference-only: unrelated Arc01–03 histories, Mycelium app/Chapter39 and plugin
human UAT. No requirement to reload entire unrelated projects.

## 3. Binding contract and recommended implementation spine

KEEP project.json testing/testing-prefix exactly jsr:@lykn/testing@0.5.2 and
the four generated programs unchanged. Baseline actual native create/build0,
four named tests4/4, warm runtime cached-only/frozen replay4/4/lock cmp0 and
existing exact local-route integration1/1 pass. The consumed three macro files
match immutable JSR0.5.2 bytes (slice-plan has exact SHA). Host and library have
independent version numbers; do not bump by label equality or claim all versions.

Allowed product edits ONLY these three SOURCE prose paths:
1. crates/lykn-cli/bundled/plugin-create/packages/plugin-create/templates/README.md
2. crates/lykn-cli/bundled/plugin-create/README.md
3. docs/guides/15-lykn-cli.md ID-00 ordinary-provider/create context.
And ONLY these BOOK paths:
4. src/part6/chapter29/7-running-tests.md
5. src/part6/chapter30/4-lykn-cli.md ordinary-provider/testing context.

Explain the deliberately retained pin, four starter test names/outcomes and
real lock ownership. A dependency-loading failure before names execute is
infrastructure evidence, not failed tests/incompatibility. Keep creator
source-only/no fetch/no installation/no publication behavior, narrow grants,
placeholder namespace, source/CLI purity, exact existing local-v2 consent and
build-policy story intact. README is EMBEDDED (scaffold.rs), so a fresh candidate
binary must generate and teach the updated README; source text alone is insufficient.

Explain actual phase boundaries without inventing stronger locks: test macros
compile away, emitting Deno.test and jsr:@std/assert. The provider's resolved
runtime lock records assert/internal and may list testing only as a workspace
declaration. Its actual deno.lock is consumer-owned; compiler config/frozen lock
is separately compiler-owned. Warm runtime --cached-only/--frozen replay is not
proof every macro-acquisition/compilation subprocess is offline/frozen.

In chapter29 add a COMPLETE generated test source example (same real import
and all four assertions/names, matching test-plugin in chapter30), with runnable
project commands and expected4passed. Every changed Book file must contribute
nonzero normal lisp selection. Its normal fence check proves compilation,
while the separate fresh actual generated provider supplies4 runtime tests;
do not add paired-output implicit evaluation, custom skip/global native dependency,
fake aliases/config or broader permissions to force the fence to run a fixture.
Cross-reference real rendered chapter.html targets plus section-name prose;
new .md/fragment links are not accepted by the actual EPUB renderer.

Use the existing exact Rust integration to verify supported local stage/link/
dispatch and negatives; preserve all original assertions and programs. No new
duplicating tests, Rust/JS edits, dependency/config/pin change, auto snapshots,
generated repair or broad permission policy. Raise a contrary finding before
expanding. Prose placement is local discretion; alternative wording must preserve
all distinctions. No global compatibility/cache audit, app/renderer/Chapter39 work.

## 4. Phase2 commands, actual oracles and evidence

Use literal SOURCE/bin,pinned Deno,Cargo,system PATH EVERY local validation:
PATH='/private/tmp/lykn-p12-a03-source/bin:/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime:/Users/oubiwann/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin'
Native `which npm node` must be1/empty BEFORE gates; never execute either tool
to check availability. No inherited/Homebrew suffix. Book adds only verified
/private/tmp/lykn-p12-a01-tools/bin at the front (mdbook/epub0.5.4/mermaid0.17.1).

New owned attempt homes: SOURCE and BOOK target/p12-a04/s01/cc01; disposable
fixtures /private/tmp/lykn-p12-a04-s01-cc01. Check exact absence incl symlinks
before creation; preserve every old attempt. XDG_CACHE_HOME=SOURCE/target/
p12-a04/s01/cc01/xdg-cache starts EMPTY. DENO_DIR=.../deno-cache may copy ONLY
readiness01/deno-cache/{npm,remote} if present, never its materialization/macros.
Label registry warmth honestly. All helper/validator/JSON/orchestration/command
logic MUST be Lykn. NO Python execution (no exception), Node/npm/Elixir/Ruby/
handwritten JS/gh--jq. Native shell only direct CLI/simple file lifecycle.

Commit exact candidate source/Book paths with both trailers after draft/self-review,
then validate that actual committed pair. Repair self-found defects in distinct
commits/attempt logs and rerun affected gates; never claim dirty/new pins were
the old run. Required serialized SOURCE gates (unique log names under cc01):
- `make check` (already includes docs; do not repeat full test-docs).
- `cargo test -p lykn-cli --test plugin_create core_created_dist_relocates_and_runs_through_public_package_link -- --exact --nocapture`.
- `make test-publishing`; `bin/lykn dist` for own five packages;
  `make check-cited-paths` against committed HEAD.
- Visible conditional receipts:
  `cargo test -p lykn-cli --test publishing_dry_run npm_dry_run_produces_expected_file_list -- --exact --nocapture`
  and `cargo test -p lykn-cli --test publishing_real_packages real_packages_dry_run_npm -- --exact --nocapture`.
  Report both bodies SKIP/UNRUN, regardless of Cargo green; no pack/readiness claim.
Known loopback/registry sandbox boundaries may use narrow authorized tool
escalation up front. Keep actual failures/warnings/unruns, never filter/weaken gates.

From a genuinely new empty fixture outside checkout ancestry, with your fresh
candidate own-bin: `lykn plugin create test-plugin --path /private/tmp/lykn-p12-a04-s01-cc01`, then
from that provider `lykn build`, `lykn test`, `lykn dist`. Require exactly the
four greeting/default-name/Unicode/empty-name names and4passed/0failed. Inspect
the newly generated README, unchanged project pin and program bytes, actual
fresh macro identities and real lock. Snapshot lock, then actual
`lykn test -- --cached-only --frozen`: again4/4 and native lock cmp0. Snapshot
actual generated test harness before subsequent commands clear it. Existing
exact Rust test additionally supplies complete public link/dispatch/denial/
recovery outside source ancestry, no fabricated package lock/publication.
Observe current bin/release hashes and compare freshly extracted compiler,
config and lock with current source after a REAL current-host operation.

From SOURCE cwd, with the same literal restricted PATH/XDG/DENO_DIR, execute
`bin/lykn test --docs /private/tmp/lykn-p12-a03-book/src/part6/chapter29/7-running-tests.md --docs /private/tmp/lykn-p12-a03-book/src/part6/chapter30/4-lykn-cli.md --fence lisp`
into new target/p12-a04/s01/cc01/book-fences01.log.
Require actual nonzero per-file counts,0fail; immediately
copy SOURCE/target/lykn/test/doctest to new BOOK/target/p12-a04/s01/cc01/book-doctest01.
Do not assume docs --out-dir works. Any separate changed source-fence run needs
its own immediate snapshot; never relabel the full-source ephemeral harness as
archived. Real shell/project commands above are separate acceptance evidence.

From BOOK: strict Book PATH `make test-build`, derive actual count, then STOP READY
for renderer. Exact NEW output/log paths are:
/private/tmp/lykn-p12-a03-book/target/p12-a04/s01/cc01/book01
/private/tmp/lykn-p12-a03-book/target/p12-a04/s01/cc01/render01.log
CDC/root OTHER ACTOR must execute FOUR separate immediate native !-e/!-L
checks, then explicitly release you. Your own check is insufficient. Existing
or dangling path: STOP/new numbered literal paths/checkpoint, no clean/reuse.
Only AFTER that release, execute this exact normal command from BOOK:

```sh
PATH='/private/tmp/lykn-p12-a01-tools/bin:/private/tmp/lykn-p12-a03-source/bin:/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime:/Users/oubiwann/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin' make build-mdbook PUBLISH_CONTENT=target/p12-a04/s01/cc01/book01 > target/p12-a04/s01/cc01/render01.log 2>&1
```

Known Book image network needs allow narrow tool escalation; no product grant.
No default `make build`, BUILD_DIR, clean/Calibre/PDF, overwritten output or
historical exception. Inspect actual HTML/EPUB full changed prose/programs,
ZIP CRC and actual href/destination/anchor/previous-next/nav entries. No implied
browser/ereader visual or human edition acceptance.

## 5. Return and endpoint

Yield CLEAN committed paired product candidates, exact allowed changed files,
complete cc-evidence.md including initial intake/actual attempts and actual
closing-report.md perP01–P10. P09/P10 are explicitly CDC-owned remote/closure
work and remain open in your return; no future receipts or self-acceptance.
Identify commands/exits/counts/identities/limits/source+Book pins and useful
original evidence homes. Explain unchanged-pin decision and scope-as-delivered
versus specified; do not claim all generated/full-source outputs archived.

Source/Book commits ONLY the five allowed paths, `git commit --only` explicit
paths and contiguous trailers:
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>
No planning Git/fetch/rebase/integration/push by CC. CDC independently reviews/
reproduces and owns fresh refs/recovery/revalidation/FF-only release0.6/Bookmain
normal push, exact sourceCI/Pages/latest actual bytes/digest/navigation and
integrated fresh own-bin/five-packages/provider route. Complete planning close/
retro/push/readback precedes S02. Root is read-only transport. Stop your slice
at stable yield; no registry/tag/main/0.7/0.8/new feature or next-slice edits.
