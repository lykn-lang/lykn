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
