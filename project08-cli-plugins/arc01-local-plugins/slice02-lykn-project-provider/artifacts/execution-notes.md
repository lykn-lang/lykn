# S02 CC execution notes

## Intake and readback

2026-12-08, before source edits. Requested CC role configuration: OpenAI
gpt-6-luna/high; no fallback. Operator-authorized Autonomous Mode covers
Arc01 only. This is doer evidence for CDC; it is not independent acceptance.

### Assignment and identities

- Issued input: `cc-prompt.md`, initial S02 assignment at planning
  `bc35dfe6db174cdf2abe8d047e1aebf88ee40a8a`; its full prompt and required
  reading manifest were loaded. It allows only the two named Rust CLI sources,
  one Rust integration test, three Lykn fixtures, and README/CLI-guide/skill
  docs; permitted planning return paths are this slice ledger/status,
  execution-notes and closing-report. Five correction passes maximum.
- Slice contract: `slice-plan.md`, loaded in full; nine open acceptance rows in
  `ledger.md`, loaded in full. All remain open pending independent review.
- Source home: `lang/.worktrees/0.6.x`, `codex/cli-plugins-local`, clean at
  accepted S01 `3d3a9febf46183f832befccb15eb12db610a0407` before edits.
  Planning home: `.worktrees/planning`, branch `planning`, clean at the issued
  assignment commit. Source/release baseline `release/0.6.x` remains unchanged.
- Governance loaded: repository `AGENTS.md`, source `AGENTS.md`, planning
  `AGENTS.md`, and `project08-cli-plugins/AGENTS.md`. They establish dedicated
  task branch ownership, separate planning/source homes, explicit-path commits,
  contiguous Codex/Billo trailers, full `make check`, no gate weakening, and
  Lykn-first authored helper/validation/orchestration logic. No Python execution
  or handwritten JS/Node/shell helper logic is permitted; generated output is
  confined to owned ignored `target/` paths.
- Project/arc context: current authority, requirements/DoD, Arc01 roadmap and
  workflow from `project-plan.md`; complete `arc01-local-plugins/arc-plan.md`
  and arc ledger; the relevant product boundary, core ownership/failure
  isolation, Invocation v1 and Local Lykn provider sections of
  `artifacts/plugin-contract.md`; accepted S01 corrected source, CDC review,
  closing report and retrospective. S01 is independently accepted; S02 is the
  sole active implementation; S03 and later arcs are not dispatched.

### Installed and repository guidance applied

- collaboration-framework / engineering-methodology: Roles and Shared
  Invariants, Two-Contributor Workflow, Autonomous Mode; CC supplies attested
  proposed-done evidence and CDC independently reviews. Scope changes return to
  the plan owner.
- engineering-methods: implementation prompt intake and source-reconnaissance
  contract; load complete inputs, cite sources, resolve actual APIs, then work
  against the assigned recipe.
- work-verification: Ledger Discipline, Evidence Strength and Row Closure;
  preserve all nine rows, claim only attested evidence, and return a complete
  row walk without self-acceptance.
- testing: Testing Discipline and Validation Gates; actual process/provider and
  consumer boundaries plus credible negative controls, preserve all failures,
  and run named focused suites and canonical Make gate.
- rust-guidelines: CLI-10 (derive-owned parser structure), EH-04 (named error
  values), AP-02 (borrowed paths/slices), AP-09 (propagate user/config errors;
  no panic path). Clap wrapper APIs were checked in the locked Clap Builder
  4.6 source when parser-state testing applies.
- Repository `skills/lykn/SKILL.md`: Before You Do Anything and module/CLI
  workflow guidance; use Lykn source specimens, supported CLI and compiler-
  owned output. `docs/philosophy.md`: Principles, Implications and the adopted
  root-import ownership decision in design question 6; package workspace
  imports remain authoritative, and generated JS is an implementation detail.

### Source reconnaissance and binding readback

- Accepted `crates/lykn-cli/src/plugins.rs` currently has an executable-only
  private provider, one indexed discovery/validation path, static catalogue,
  five-field v1 context, exact native tail and inherited child lifecycle. S02
  extends the validated provider value to executable/project variants while
  preserving that route and shared name/core/duplicate/error behavior.
- `crates/lykn-cli/src/main.rs`: `RunRuntime` is the existing flattened
  Clap-derived permission/cache/frozen input; `deno_args()` normalizes it.
  `cmd_run` owns consumer-root cwd/config and `cmd_build` delegates to
  cwd-sensitive `dist::build_project`. S02 only exposes the private runtime
  fields to the sibling plugin module as needed; it does not change ordinary
  `run` semantics. Provider preparation therefore must be a checked child of
  the actual `current_exe`, `build`, with cwd set to the distinct provider root.
- `crates/lykn-cli/src/config.rs`: `ProjectConfig`, `PackageConfig`,
  `workspace_members`, `short_name`, and package reader provide the assigned
  metadata path. `read_overlay_imports`/`write_effective_deno_config` are
  cwd-sensitive and malformed overlays currently collapse to empty. For this
  adapter, parse provider `project.local.json` strictly at its root and emit an
  explicit provider-owned import map only when its imports are nonempty; keep
  `project.json` unmoved as Deno config.
- `crates/lykn-cli/src/dist.rs::build_project` builds all literal provider
  workspace members at `target/lykn/build/<short>` and preserves nested paths.
  The prompt rejects selective-build/compiler APIs. Provider exports choose
  only a safe exact `.` or `./...` public key and `.lykn`/`.lyk` map to built
  `.js`; `.js` remains valid. Exact package identity, unique short output
  names, runnable non-macro package, and same-canonical-root rejection are
  checked before build.
- Runtime belongs to provider `project.json`, provider lock and provider
  overlay; consumer explicit `runtimeArgs` are parsed with a help/version
  disabled wrapper over `RunRuntime`, stored only after `deno_args()`
  normalization, and relative permission scopes resolve from consumer cwd.
  Config/lock/import-map/permission-set/watch/inspector/script injection and
  positionals are invalid. Run Deno with consumer root cwd, provider config
  unmoved, selected provider lock/import map and exact native tail. Do not
  modify consumer config, lock or output. Failed preparation never runs prior
  output.
- S02-01 through S02-09 retain their ledger meanings: static shared v1
  validation; public exact export selection; fresh provider self-build and no
  stale fallback; broken-consumer independence; provider config/import/lock
  ownership with consumer context; explicit runtime grants/status; three docs;
  focused plus full and committed-citation gates; and candidate/intake/row-walk
  evidence. Focused commands are the binary, `plugins_project`,
  `plugins_executable`, `run_permissions`, and `scaffold_runway` suites, followed
  by unchanged `make check`; post-commit run `make check-cited-paths`.

No design ambiguity requiring a scope or contract decision was found in this
intake. Implementation proceeded under the issued authority.

## Implementation and validation return

### Candidate and scoped paths

- Source candidate: `fddcc20f3928438a9efbfffaa7b8bdd90ec8794a`,
  `feat(cli): add local Lykn project plugins`, on `codex/cli-plugins-local`.
  The source worktree is clean after the commit. The commit contains exactly
  these nine allowed paths: `README.md`, `crates/lykn-cli/src/main.rs`,
  `crates/lykn-cli/src/plugins.rs`,
  `crates/lykn-cli/tests/plugins_project.rs`, the three assigned Lykn fixtures
  under `crates/lykn-cli/tests/fixtures/plugins/`,
  `docs/guides/15-lykn-cli.md`, and `skills/lykn/SKILL.md`. No dependencies,
  compiler/stager APIs, public SDK, or consumer output were added. Release ref
  `release/0.6.x` remains `82f1b65b92529979afd6c624183912ca31453927`.
- The adapter now validates executable and local-project provider kinds in
  shared discovery, preserves the executable child path, builds a distinct
  provider through the actual CLI host, selects exact workspace package
  exports, and runs with provider config/lock/overlay while retaining consumer
  cwd, context and native tail. It rejects same-root use, invalid exports and
  runtime injection, and failed provider builds cannot fall through to stale
  output. Project fixtures and the real-process integration harness exercise
  these boundaries. The guide includes a scaffold-backed author/consumer
  recipe; README and repository skill explain the new provider.
- Source self-review: `git diff --check` passed before commit; commit path list
  was explicitly scoped. There are no uncommitted source paths.

### Focused checks

All commands exited 0; exact Rust summaries were:

| Command | Result |
|---|---|
| `cargo test --locked --offline -p lykn-cli --bin lykn` | 207 passed, 0 failed/ignored/filtered |
| `cargo test --locked --offline -p lykn-cli --test plugins_project` | 7 passed, 0 failed/ignored/filtered |
| `cargo test --locked --offline -p lykn-cli --test plugins_executable` | 4 passed, 0 failed/ignored/filtered |
| `cargo test --locked --offline -p lykn-cli --test run_permissions` | 16 passed, 0 failed/ignored/filtered |
| `cargo test --locked --offline -p lykn-cli --test scaffold_runway` | 1 passed, 0 failed/ignored/filtered |

The gate also ran these suites successfully; their relevant summaries are
recorded here without aggregating unlike populations: CLI binary 207, CLI
library 99, language library 1217, plus the focused integration populations
above. Rust workspace test results all reported zero failures.

### Canonical gate and preserved failures

The unchanged canonical `make check` completed successfully with the narrow
network permission required for existing isolated macro-cache downloads. Its
actual captured output is the ignored source artifact
`target/lykn/s02/make-check.log` (not a source commit). `check-deps`, release
build, Clippy, format, syntax, lint, Rust workspace tests, documentation checks
and citations passed. The whole-project summaries were 1578 JS/Lykn tests over
67 steps, 482 documentation tests, and citation census 64 documents / 601
historical citations accepted. Lint checked 188 files with no findings. The
log has no `warning:` lines and ends `All checks passed (build + lint + test)`.
No check was skipped or weakened.

Earlier genuine observations are retained rather than erased: first gate run
failed citations because test prose contained a non-repository path; after
correcting that, the next gate reached Clippy and identified `== false` and a
one-element `vec!`; both were corrected without lint suppression. The next
default sandboxed run then passed build/lint/citations and failed four existing
`binding_scan_shadows_macros` cases because isolated macro-cache DNS access was
restricted while fetching pinned npm dependency `astring@1.9.0`. The authorized
narrow network run passed. A second captured escalated run, already in flight
when CDC asked not to run further gates, also completed exit 0; it adds no
separate acceptance population. Focused test development also caught and
fixed overlay path expectation, a `lock:false` setup mistake in the default
lock oracle, and a fixture alias aimed at source instead of built output. These
were corrected before the green gate. No known test or gate failure remains.

After source commit, `make check-cited-paths` at committed HEAD
`fddcc20f3928438a9efbfffaa7b8bdd90ec8794a` exited 0: 64 documents on the task
branch and 601 historical citations accepted. No further full-gate rerun was
made after CDC's instruction to stop gate/capture runs.

### Nine-row return walk (attested; open for CDC)

| Row | CC evidence and disposition |
|---|---|
| S02-01 | Attested: binary schema/parser tests; project integration tests cover invalid runtime flags, cross-kind duplicate/core collisions, unrelated command survival, and static help/list. Open pending CDC reproduction. |
| S02-02 | Attested: project integration tests exercise named and string exports, `.lykn`/`.lyk`/`.js`, missing package/export, traversal, and distinct `.` control. Open. |
| S02-03 | Attested: real provider build/edit/reinvoke/invalid-source flow verifies changed helper and no stale marker; build uses actual host and provider cwd. Open. |
| S02-04 | Attested: integration test positively fails broken consumer core build while provider invocation succeeds; consumer files are checked unchanged. Open. |
| S02-05 | Attested: real provider alias beats consumer poison; overlay override/rebasing, default/custom/false provider locks, consumer cwd/context/tail and consumer-state preservation are exercised. Open. |
| S02-06 | Attested: scoped read deny/allow/deny, no-prompt, runtimeArgs validation, numeric exit 17, plus existing run-permissions regression. Open. |
| S02-07 | Attested: README, CLI guide and repository skill updated; integration executes the documented `lykn new` provider recipe; docs pass 482/482. Open. |
| S02-08 | Attested: five focused suites and unchanged `make check` pass; committed-HEAD citations pass. Prior failures and narrow DNS condition are recorded above. Open. |
| S02-09 | Attested: this intake/readback, scoped source commit, exact path inventory, full-gate artifact pointer and row walk are provided. Independent CDC review and retrospective remain open. |

No structural plan change or bubble-up was needed. CDC owns independent
reproduction, row closure and acceptance; this return does not claim S02
accepted. No later slice was started.

## Correction 01 intake and readback

2026-12-08, before correction edits. Current issued input is
`cc-prompt-iteration01.md`, correction 1/5, at planning issue commit
`d376c681467983b7646d7768a404c803df173de3`. I loaded the full correction,
initial `cc-prompt.md`, full current `slice-plan.md`, `ledger.md`,
`cdc-verification.md`, prior `closing-report.md` and `artifacts/execution-notes.md`,
plus source/planning/project `AGENTS.md`. I re-read the actual `parse_entry`,
`clean_relative_export`, colon path unit, complete project harness relevant
setup and F03 tests, and accepted S01 executable Harness's panic-preserving
Drop implementation. Installed collaboration-framework Two-Contributor /
Autonomous, work-verification correction evidence, testing discipline/gates,
and Rust CLI/error/ownership guidance remain as recorded in the first intake;
no routing or contract question changed. Deno permission-set behavior was
checked in the official Deno configuration reference: a named/default set is
activated with `-P`; merely declaring it in the provider config does not grant
it. No new docs or public contract are authorized by this correction.

The amended source identity is `37c472b2b35e854f6c73a8df420c0e12222b1a8d`,
tree `921f9aa2905e87a2bbf90f7cb9b517836a65eb28`; it replaces historical
return ID `fddcc20f3928438a9efbfffaa7b8bdd90ec8794a` only because commit
message LF trailers were repaired, with identical product tree. Planning is
clean at the issued `d376c681`; its prior message-only amendment is
`f8298fba769cca7dc9728cc03d4b028b2f36631f`, tree
`790b5eeca4f3b2d785a6d0baa4156a8262454626`, historically replacing
`9c199b6b1a16c125a82eceea2762c506900a1ab8` with identical tree. Release ref
remains `82f1b65b92529979afd6c624183912ca31453927`. The correction preserves
the nine-file source allowlist and permits this slice's existing evidence,
ledger and status paths only. Both task branches were clean before edits.

After this intake, CDC received the requested bounded planning-only window and
committed `cd5bcb6eee67aa1523ae59898bae8c5a01ee5461`, changing only the parent
Arc01 plan and new unissued Slice03 draft files. My S02 intake note remained
unstaged. CDC returned planning mutation ownership before I resumed this
S02-only return update. The Slice03 draft remains unissued and no S03 work was
performed.

Correction readback, tied to preserved CDC findings and ledger rows:

- **F01 / S02-01, S02-02:** the schema in `slice-plan.md` defines `.` or
  clean `./...`. `plugins.rs::parse_entry` currently only checks string type;
  `resolve_project_export` delays format checking until after provider I/O.
  Reject malformed spelling in shared metadata-only discovery with indexed
  diagnostics while leaving provider existence/export-target checks for
  invocation. The real CLI witness uses malformed registrations with missing
  provider roots, one valid unrelated registration, list diagnostics, invalid
  selection diagnostics and no generated preparation output.
- **F02 / S02-09:** `plugins_project::Harness` presently owns an unconditional
  `TempDir`. Mirror `plugins_executable.rs::Harness`: `Option<TempDir>` and a
  Drop guard that takes/keeps only this test's directory when unwinding and
  reports the preserved path; ordinary successful teardown still cleans it.
  This applies to all tests, including the actual scaffold flow. Preserve prior
  failure observations in their original history; do not reconstruct them.
- **F03 / S02-01, S02-06:** in the isolated-registration test, consumer-authored
  runtime args must explicitly grant only LYKN context env reads, then the
  valid unrelated provider must actually execute successfully and print its
  marker beside invalid/duplicate/core registrations. In the actual scoped
  read deny/allow/deny process test, set provider `project.json` to declare a
  default read permission request; no-grant/no-prompt must still deny, explicit
  consumer allow succeeds and deny blocks. Runtime `-P` remains rejected.
  Finally, the pure import-path test must compute expected output with native
  `Path::join` instead of Unix separators while preserving colon-vs-scheme
  assertions. No platform claim or provider grant is added.

All correction work stays within `plugins.rs`, `plugins_project.rs`, this
execution note, S02 ledger/status/report. No implementation edits were made
before this readback was recorded.

## Correction 01 implementation and validation return

- Source commit `c8251a68d1cec21aa2d99bf375db35a0e5437252` on
  `codex/cli-plugins-local`, tree `25f3729a2ccbb8582a879ed8d73df6ce5c7ff351`.
  It changes exactly `crates/lykn-cli/src/plugins.rs` and
  `crates/lykn-cli/tests/plugins_project.rs`. The initial S02 product tree and
  all earlier evidence remain intact; amended baseline `37c472b2` and returned
  initial ID `fddcc20f` are both preserved above. `release/0.6.x` remains
  `82f1b65b92529979afd6c624183912ca31453927`.
- F01: `parse_entry` now applies the pure clean-export predicate during
  registration validation. Actual `plugin list` with empty, bare-private and
  parent-traversing keys plus a valid unrelated entry returns 2, reports each
  indexed registration, omits the invalid names and retains the valid name.
  Selecting each invalid name returns its indexed format diagnostic2. The
  missing provider roots remain absent and no provider build output is created.
  CDC also independently prechecked the formerly failing static fixture against
  the new binary before commit: list and selection both returned indexed
  diagnostics without listing or preparing that entry.
- F02: project Harness now mirrors the accepted executable Harness's
  `Option<TempDir>` unwind guard: on panic it keeps only its own fixture and
  reports the resulting path; normal completion still drops the tempdir. This
  covers the shared harness used by the scaffold case. No new forced-panic
  test or historical fixture reconstruction was added.
- F03: the invalid/duplicate/core test keeps explicit fixture-only env grants
  and now invokes `valid-tool` successfully, asserting `PROJECT_PLUGIN`; before
  invocation it still proves static catalogue did not prepare output. The
  actual scoped read case now declares provider `permissions.default.read=true`;
  with no consumer read grant and `--no-prompt`, Deno denies the read, explicit
  consumer scoped allow succeeds, and consumer deny wins. Existing parser unit
  checks reject bare `-P`, `-P=...`, and `--permission-set=...`. The colon-path
  unit compares against `root.join(...)`'s native path rendering while still
  asserting URI schemes are preserved.

### Correction 01 check results

All required focused commands exited 0, with zero failures, ignored or
filtered tests:

| Command | Result |
|---|---|
| `cargo test --locked --offline -p lykn-cli --bin lykn` | 207 passed |
| `cargo test --locked --offline -p lykn-cli --test plugins_project` | 8 passed |
| `cargo test --locked --offline -p lykn-cli --test plugins_executable` | 4 passed |
| `cargo test --locked --offline -p lykn-cli --test run_permissions` | 16 passed |
| `cargo test --locked --offline -p lykn-cli --test scaffold_runway` | 1 passed |

Source self-review was limited to the two authorized paths; `rustfmt --edition
2024` and `git diff --check` passed before commit. The mandatory unchanged
`make check` was invoked once from the outset with the narrow authorized
network route and captured at ignored source output
`target/lykn/s02/make-check-correction01.log`; it exited 0. Check-deps, release
build, Clippy, format, syntax, lint, Rust workspace tests and docs all passed.
The current project-provider suite passed 8/8 inside that gate; JS/Lykn was
1578 passed over 67 steps; docs 482 passed; citations were 64 documents / 601
historical citations. No `warning:` lines, failed checks, skips or unrun gate
populations were observed; log ends `All checks passed (build + lint + test)`.
This preserves the original prior gate failures recorded above without
repeating the green full gate.

The required post-commit `make check-cited-paths` at
`c8251a68d1cec21aa2d99bf375db35a0e5437252` exited 0 (64 documents, 601
historical citations). `git show` displayed real LF-separated source message
trailers; `git interpret-trailers --parse` independently returned exactly the
contiguous Codex and Billo trailer lines. Source worktree is clean after commit.

### Correction 01 nine-row delta (all attested/open)

| Row | Added correction evidence; disposition remains open |
|---|---|
| S02-01 | F01 indexed metadata-only rejection/list-survival witness; F03 valid unrelated provider is actually invoked beside invalid/duplicate/core entries. |
| S02-02 | F01 proves empty, bare-private and parent-traversing public keys reject before provider inspection. |
| S02-03 | No change; initial actual-host/refresh/no-stale attestation remains on same-tree feature content. |
| S02-04 | No change; initial independent broken-consumer control remains on same-tree feature content. |
| S02-05 | No change; initial provider ownership/context/tail controls remain on same-tree feature content. |
| S02-06 | F03 proves provider permission request is not an implicit grant; consumer allow/deny still governs and all `-P` spellings are rejected. |
| S02-07 | No change; guide/scaffold docs remain unchanged and were covered by the current full docs gate. |
| S02-08 | Current five focused commands, current full gate and current committed-HEAD citations passed; prior failure history retained. |
| S02-09 | F02 preserves future failed harness fixtures; corrected source identity, exact paths, LF trailers and return evidence are now reviewable. |

All nine rows stay open for CDC independent reproduction and acceptance. The
initial failed review remains in `cdc-verification.md`; it was not edited.
