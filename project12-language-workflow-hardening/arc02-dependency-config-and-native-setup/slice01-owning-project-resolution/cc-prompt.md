# CC assignment — Project12 Arc02 S01 owning project resolution

Issued2026-12-17. Selected implementation CC: OpenAI gpt-6-luna, high reasoning,
fresh fork-none. CDC: OpenAI gpt-6.1-sol high. Autonomous Mode authorizes the
whole two-slice Arc02 and ordinary corrections, maximum5 real refinements per
slice; this assignment implements S01 only. Stop before Arc03. Root is UI/
transport. No model substitution or repeated Operator confirmation is needed.

## Outcome, exact homes and first checkpoint

Make ordinary `lykn add` prepare the same owning committed project.json it edits.
Fix D-2612-ADCF/DX01 across latest metadata eval, info/cache and best-effort kind
eval, preserve failure/config/lock/overlay/permission behavior, and deliver the
paired source guides plus both chapter30 Book lessons in this same slice.

Source /private/tmp/lykn-p12-a02-source, codex/p12-a02-source, clean pinned input
c1b83f6447b218b747432f16ab1e0fb44c5e91d0. Book
/private/tmp/lykn-p12-a02-book, codex/p12-a02-book, clean pinned input
8fa1a55dc674a17c0eeb6069ce3cb2b8faed0199. Revalidate actual branch/HEAD/status.
Planning is /Users/oubiwann/lab/lykn/lang/.worktrees/planning. Other conversations'
untracked/staged/committed work is protected; never stash/move/reset/commit it.

**Phase1 is intake only.** Completely load the manifest, recover truncation,
record actual reading coverage and independently write a source-cited contract
readback in this slice's artifacts/cc-evidence.md. No source/Book edits, code
patch inspection from another attempt, build, test or Git/index mutation yet.
Confirm both task trees still clean at the exact inputs and stop internally.
CDC reviews coverage/readback against actual owners, records a committed pre-edit
checkpoint and explicitly releases phase2 without asking Duncan again. A fluent
receipt is not independent evidence of comprehension; code/behavior gates remain.
Missing/conflicting required inputs block only dependent work; report exact gaps.

## Required-reading manifest

Order below is binding. Bare Required-full means the whole text, tables/code/
appendices included. Read contiguous bounded ranges and inspect complete output;
tool exit0, headings, hashes, summaries or another agent's receipts do not load
content into your context. Recover every truncation/ellipsis before dependent
implementation. Record document state/ranges/tool evidence where available,
conditional decisions, source/query coverage and missing inputs separately.
Resolve installed skills through this session's catalog/root mapping rather than
inventing personal paths or replacement copies. This is a bounded packet for
one small native context-threading change, meaningful CLI controls and two
lessons; shared-document sections are bounded below to retain implementation
and correction headroom, not to skim required material.

1. **Required-full, before edits:** this prompt, sibling slice-plan.md and
   ledger.md; artifacts/baseline-and-residual.md. These define the current
   contract, actual red/clean controls, algorithm, tests and P08 residual.
2. **Required-full:** source and Book AGENTS.md; source skills/lykn/SKILL.md
   and docs/philosophy.md at the pinned source. They define source-only user
   workflows, tool restrictions, ownership, paired Book and generated outputs.
3. **Required-full:** arc02-dependency-config-and-native-setup/arc-plan.md and
   ledger.md. **Required-section:** project-plan.md Active Arc02 authority,
   Mandate/permanent mapping, Lykn Book delivery, Verification/integration/exit;
   project ledger P12-02/05/07/08/09 and definitions. Arc01 history is provenance,
   not new work or a future preservation waiver.
4. **Required-section:** assessment-and-design.md dependency-setup/native rows,
   Design direction config/native decisions, baseline/evidence limits. Intake
   backlog/full-stack-2026-12-16/README.md DX01 and DX07 plus provenance.md full;
   actual add config fixtures and all three add logs. Read DD-63 accepted design
   sections2,3(a/b/f),5–7; P08 slice01 reconciliation scope/ledger including
   AD-SP01 and dependency-lifecycle arc Capability, Existing work and Required
   design decisions. Why: raw versus overlay, partial failure, exact pins and
   honest unselected lock/cache lifecycle boundaries.
5. **Required-full skill entrypoints:** collaboration-framework, project-
   management, engineering-methods, work-verification, agent-coordination,
   testing, code-review, methodology-stewardship, rust-guidelines and javascript-
   deno-guidelines. **Required guides:** project-management guides README then
   01/04/05 full,02 canonical layout/verification/retrospective and iteration
   filename/preservation sections,03 issuing/executing iteration plus actual
   scope/authority rules; engineering-methods01 roles/shared invariants and
   Autonomous Mode,07 implementation-prompt/intake full; work-verification01–05;
   testing03 validation/proportionate-proof; methodology-stewardship01 retrospectives.
   These are operational constraints, not authority to add unrequested roles,
   cross-project work or registry publication.
6. **Required-section domain guides:** rust11 anti-patterns AP-02/AP-09 with
   their definitions,14-cli-tools configuration CLI-31 and testing CLI-34/37/38;
   JS/Deno guide's testing/subprocess/permission/no-Node sections as located by
   its entrypoint. Why: borrowed native paths, recoverable errors, explicit owner
   precedence and real child/failure oracles. Preserve project std Command/
   tempfile conventions, no new dependency or error-framework migration.
7. **Required source code:** full add.rs; main.rs find_config_in/find_config,
   dev_config, cmd_add and all queried callsites of the three add helpers;
   config.rs514–735 raw/effective/overlay and relevant lock model; existing
   run_permissions.rs fixture/command/actual-Deno controls and source_context_
   path_routing.rs native CLI convention. Read Makefile full relevant build/
   fresh/test/check/cited/package targets and source project.json/Cargo metadata
   before choosing commands. Query every changed helper caller and inspect all
   results, not a sample. No ordinary library-add integration harness exists;
   new crates/lykn-cli/tests/dependency_add.rs is the focused home.
8. **Required-full Book lessons:** src/part6/chapter30/4-lykn-cli.md and
   5-project-structure.md at8fa, including long plugin material to preserve.
   Book Makefile,book.toml and actual formatting/preprocessor requirements.
   **Required-section source guides:** guide10 root layout/config/import/lock/
   workflow sections ID-02/03/13/15/16/22/26 and summary; guide15 ID-00/01,
   ID-04a, ordinary-add/plugin distinction and current quick reference. Load
   any additional complete passage before changing it. Do not copy the old
   blanket root-deno.json or zero-node_modules claims into the new teaching.

Your contract readback must connect the three source call routes to explicit
raw config/native args/root cwd, exact state ordering and legitimate partial
failure, overlay/lock ownership, the compact-splicer residual boundary, concrete
CLI oracles, paired lessons/gates and final delivery. Cite actual symbols/
sections and identify a tempting wrong fix (e.g. info-only, forcing auto or
using dev effective config). Challenge an inaccurate recipe before editing.

## Binding design and implementation spine

At sourcec1b main.rs1140–1208 already finds the absolute owning project.json
before latest lookup, then computes exact import pairs, upserts before cache,
and calls kind detection only after cache succeeds. add.rs has three subprocess
routes: latest eval, info, kind eval. Its private run_deno inherits ambient
configuration and cwd. A fixed-pin info-only correction leaves latest broken.

1. Thread that same project_json:&Path through resolve_latest_version,
   cache_specifier and detect_kind; update all callers. Recommended private
   runner shape takes subcommand, trailing native args and project path,
   constructs `deno SUBCOMMAND --config PROJECT_JSON ...` and sets child cwd
   to that config's parent. Use Command.arg(Path)/OsStr, never a shell command,
   lossy path string or global cwd mutation. Keep existing error/stdout handling
   shared, with a fallible parent/path boundary instead of production unwrap.
   Private names/factoring are local discretion; contract-preserving alternatives
   must explain their source-grounded rationale on return.
2. Use raw committed project.json for registry preparation. Do not call
   dev_config/write_effective_deno_config or change project.local.json. Respect
   owner nodeModulesDir and default/custom-relative/false lock configuration.
   Do not force auto, a lock path/format, frozen mode, grants or lifecycle flags.
   Deno may prepare owner-root cache/node_modules/lock under that chosen config;
   inspect actual state instead of claiming zero mutation or a new lock lifecycle.
3. Preserve ordering: parse/project errors retain existing usage behavior;
   no-version metadata failure precedes imports upsert. Fixed-pin cache failure
   still leaves the exact written pair and exits1 with honest retry warning.
   Kind metadata remains best-effort Runtime on failure. No rollback/range engine,
   generic doctor/install command, add selector, native install or registry policy.
4. Add focused real CLI controls from the matrix below. Preserve existing
   unit pin/parser/splice behavior and broader source gates. No generated JS/maps
   edits or automatic snapshot acceptance. The separate compact-splicer defect
   stays explicitly received by P08 AD-SP01/D-2612-ACSP with its exact witness;
   never call that valid JSON unsupported or hide it by claiming all add inputs
   repaired. Unrelated parent/member/overlay/config-setting controls remain binding.
5. Update docs/guides/15-lykn-cli.md ordinary add reference and guide10 affected
   root/project-versus-member configuration wording. Update both mapped Book
   lessons with actual ordinary library add, useful complete consumer/commands,
   nearest owning project, exact pair and honest failed-add/lock state. Preserve
   plugin teaching and all unrelated examples. Qualify unconditional zero-
   node_modules wording for npm/native preparation. This is no new plugin contract.

## Proof matrix and concrete gates

Real CLI tests use CARGO_BIN_EXE_lykn + tempfile/Command conventions, with actual
Deno and explicit fixture cwd/env. `npm:astring@1.9.0` is already a compiler
dependency; Turso exactly0.8.4 replays the original. Tests must distinguish the
old code from the correction, not merely compare argv against a self-derived
string. Shared private command construction tests supplement real route proof,
including native config/cwd for kind eval; unchanged best-effort kind semantics
must remain tested. Actual JSR-kind success needs actual infrastructure/evidence,
not a fake success claim. Report any unreachable required population promptly.

- Fixed exact Turso under conflicting parent manual/project auto succeeds with
  no symlink, retains exact bare/slash pair and leaves parent config/lock bytes.
- Clean/no-symlink exact astring add succeeds; repeat is idempotent and preserves
  unrelated settings/order; actual Lykn consumer executes the declared dependency.
- Nested workspace/member invocation, relative source paths, spaces and Unicode
  edit/prepare nearest root; member deno metadata and parent locks remain intact.
- Actual no-version npm add under invalid ambient deno.json succeeds using the
  owning config for latest and info. Derive/record actual exact latest identity,
  do not invent a floating stored pin or hardcode an unverified current version.
- Own manual/parent auto still refuses the genuine restriction; no forced auto.
- Malformed/no-project and genuine nonexistent package controls have the right
  nonzero diagnostics/state. Network failure is not a passing package negative.
- Raw overlay sentinel, custom-relative/default/disabled lock and unrelated
  config/lock controls establish owner bases and untouched nonowners. Record
  generated lock/cache state; do not promise unsupported atomic rollback.

All initial output homes are NEW and attempt-specific. Source
target/p12-a02/s01/cc01/; Book target/p12-a02/s01/cc01/. CDC baseline outputs
target/p12-a02/s01/cdc-baseline/ already exist and must never be overwritten.
Future correction NN gets a new numbered prompt and ccNN directory, never
reuse old logs/render paths. No broad clean command. Use Lykn for authored
helpers/validators/orchestration/JSON/command construction; **NO Python execution,
npm/Node executables or Elixir**. Contributor Cargo/Deno/Make are permitted.

After checkpoint release, commands from SOURCE (explicit PATH contains task
bin, Deno2.9.6, Cargo/system, excludes npm/Node; standard cached DENO_DIR):

```sh
mkdir -p target/p12-a02/s01/cc01
make fresh-artifacts > target/p12-a02/s01/cc01/fresh.log 2>&1
cargo test -p lykn-cli --test dependency_add -- --nocapture > target/p12-a02/s01/cc01/focused.log 2>&1
make check > target/p12-a02/s01/cc01/check.log 2>&1
```

The focused command names the new home above; keep meaningful package/delivery
coverage from required Make targets. make check includes docs; do not repeat
make test-docs without new reason. Committed source citation gate must pass
after the source commit; use `make check-cited-paths` with a new cc01/cited.log.
Keep any sandbox subprocess/loopback/network failure and rerun only through
the actual narrow tool-approved permission, not changed test/config/grants.
Rebuild actual source/bin after final edits; stale artifact guards are binding.

Book proof (create its NEW cc01 directory first), native candidate host from
SOURCE and actual repeatable selectors:

```sh
bin/lykn test --docs /private/tmp/lykn-p12-a02-book/src/part6/chapter30/4-lykn-cli.md --docs /private/tmp/lykn-p12-a02-book/src/part6/chapter30/5-project-structure.md --fence lisp --out-dir /private/tmp/lykn-p12-a02-book/target/p12-a02/s01/cc01/fences > /private/tmp/lykn-p12-a02-book/target/p12-a02/s01/cc01/fences.log 2>&1
```

Inspect actual generated/selected/skipped/passed counts and exact fence population.
Execute every changed ordinary-add/consumer/failure shell recipe in a new owned
cc01/book-example workspace with the actual candidate Lykn; never count code
fences alone as config/cache or runtime proof. Never execute literal publish
examples to validate prose. Run normal Book commands from BOOK with the verified
task-local mdbook/epub0.5.4 and Mermaid0.17.1 tool path, Cargo/system PATH:

```sh
make build-mdbook PUBLISH_CONTENT=target/p12-a02/s01/cc01/book > target/p12-a02/s01/cc01/render.log 2>&1
make test-build BOOK_TOOL_TARGET_DIR=target/p12-a02/s01/cc01/book-tools > target/p12-a02/s01/cc01/tools.log 2>&1
```

The literal normal-render destination is new; do not substitute an old s03/book
or arc01 path. Existing licence image network/tool-version warnings remain
visible. Inspect both complete changed HTML/EPUB lessons, surrounding prose,
previous/next destinations and EPUB navigation. Report rendered-file versus
browser/human limits honestly; no screenshot/human edition claim is inferred.

## Mutation ownership, commits and return

After internal release you exclusively own the two task trees/indexes and cc01
outputs. CDC owns planning/ref/sync. Allowed source changes: add.rs, main.rs,
focused dependency_add.rs tests and the two named source guides; other source
changes need actual necessity within this contract surfaced before editing.
Book changes are exactly the two mapped chapter30 lessons unless a concrete
dependent teaching obligation is found and CDC resolves it. No dependencies,
reader/ADT/compiler semantics, stager, plugin architecture or Chapter39 changes.

Use `git commit --only` explicit reviewed paths in each task repo; do not stage
foreign files. Both contiguous trailers are mandatory:

```text
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>
```

You may commit after implementation before acceptance; no fetch/rebase/merge/
push/publication/index changes outside these owned task commits. Never merge
planning into source. CDC performs the authorized per-close live target refresh,
necessary preserved rebase/reverification, FF-only source release0.6 and Bookmain
normal pushes, actual exact-SHA source CI/Pages/latest EPUB, then safe planning
push/readback. Formal S02 dispatch waits for all S01 rows09/10; do not infer
source-only acceptance or postpone Book.

Return canonical slice-root closing-report.md with exact paired commits and
branches, changed files, actual commands/counts/exits/warnings/failures/unruns,
all ten ledger rows, complete supporting artifact inventory and bubble-up.
Distinguish your attestation from CDC independent proof and pending remote rows.
Write actual intake/commands in artifacts/cc-evidence.md; keep long logs ignored.
Planning close files only are granted to you, no planning Git/index mutations.
Explicitly yield clean source/Book commits, both indexes and outputs; stop all
builds/writes so CDC can independently review/reproduce. CDC writes verification/
retrospective, handles receiving updates and final delivery; a fresh selected
CDC gates composed Arc02. No expanded audit or future waiver is inferred.
