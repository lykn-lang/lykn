# CC assignment — Project08 / Arc01 / Slice01

Assignment: initial implementation of explicit executable plugin commands.
State: issued on 2026-12-08 under Duncan's explicit whole-Arc01 Autonomous Mode
request. CC requested OpenAI gpt-6-luna/high; CDC requested OpenAI
gpt-6.1-sol/high, context /root/cdc_arc01; no fallback. Two-Contributor workflow
with direct routine handoffs and independent CDC slice review. The authority
includes local commits and correction iterations, not external actions or later
arcs. Current assignment must match slice-plan.md; preserve this prompt once
issued. Return to the assigning CDC context directly.

## Outcome and contract

Deliver a real `lykn NAME ...` command provided by an explicit executable
registration in an ordinary consumer's `project.json`, with static help/list,
core collision protection and the actual process argv/context/status contract.
The slice is the public CLI increment, not only a registry library or plan.

The Operator's explicit implementation request adopts this scoped contract.
Raise disagreements before dependent source changes; do not independently
redesign public behavior or weaken an evidence gate.

## Worktrees, ownership and mutation scope

Source: `/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x`, branch `codex/cli-plugins-local`,
baseline `82f1b65b92529979afd6c624183912ca31453927`. Duncan explicitly selected
this source line. The clean existing checkout was reassigned exclusively to
the task branch; release/0.6.x ref remains unchanged. Check live
branch/status/HEAD; preserve unrelated changes.
If baseline drift affects the recipe, report it to CDC before affected edits.
Do not switch to main, cherry-pick pending compiler work or create a worktree.

Allowed source paths:

- `crates/lykn-cli/src/main.rs`
- new `crates/lykn-cli/src/plugins.rs`
- new `crates/lykn-cli/tests/plugins_executable.rs`
- new `crates/lykn-cli/tests/fixtures/plugins/executable-probe.lykn`
- new `crates/lykn-cli/tests/fixtures/plugins/exit-17.lykn`
- new `crates/lykn-cli/tests/fixtures/plugins/catalogue-sentinel.lykn`
- `README.md`, `docs/guides/15-lykn-cli.md`, `skills/lykn/SKILL.md`

No Cargo dependency/lock/toolchain changes, compiler semantic edits, package
stager/linker changes, root instruction edits or unrelated refactors. Do not
edit existing permission/scaffold tests to hide regressions. If a justified
additional path is required, explain the need and obtain CDC disposition.

Planning: `/Users/oubiwann/lab/lykn/lang/.worktrees/planning`. Read its parent
contracts; write only this slice's ledger/evidence, execution assignment-history
status in `slice-plan.md`, and actual return `closing-report.md`. Supporting
evidence defaults to this slice's `artifacts/`. Do not author your own independent
verification, close an arc/project, alter parent acceptance or rewrite this prompt.
CC owns source/index plus allowed slice planning writes while implementing;
CDC suspends planning mutation until CC explicitly returns ownership. Do not
mutate parent planning, except the listed assignment-history state. No concurrent
edits/build loaders. On completion return both worktrees to CDC for review.

## Required-reading manifest and intake

Read in order before dependent edits. Resolve named installed skills through
the session skill catalogue; do not recreate personal paths or missing skills.

| Category | Input and extent | Purpose |
|---|---|---|
| Required-full | This prompt, sibling `slice-plan.md`, sibling `ledger.md` | Active assignment, nine criteria, source recipe and test oracles |
| Required-full | Source-root `AGENTS.md`; planning-root `AGENTS.md`; Project08 `AGENTS.md` | Source/plan homes, language, Git and evidence policies |
| Required-section | Project08 `project-plan.md`: current authorization/source target, requirements/DoD, scope/roadmap and workflow; Arc01 `arc-plan.md` and `ledger.md` in full | Parent obligations and limits of this increment |
| Required-section | Project08 `artifacts/plugin-contract.md`: Authority and source; Product boundary and sequencing; Slice01 binding schema; Core ownership and failure isolation; Invocation contract v1; Explicit later-scope decisions | Binding schema/dispatch/context/errors and deferred features |
| Required-section | Installed collaboration-framework: role/shared-invariant, Two-Contributor and Autonomous Mode rules; agent-coordination contributor packet/return rules; work-verification ledger/evidence/row-closure guides; testing discipline and validation gates including Proportionate Proof | Explicit authorized roles, honest evidence and required validation |
| Required-section | Installed rust-guidelines: CLI `CLI-10`, error handling `EH-04`, anti-patterns `AP-02`/`AP-09`, trait guide `TR-15`; entrypoint routing as applicable | Applied API/error/ownership/CLI choices in slice plan |
| Required-full | Source `docs/philosophy.md`; `skills/lykn/SKILL.md` | Source-first public workflow and valid Lykn specimen authoring; philosophy prevails on known skill wording drift |
| Required-section | Source `main.rs`: Cli/RunArgs/Commands/main, config discovery, run wrappers and current parser tests; `config.rs`: ProjectConfig/root/overlay reads; `util.rs`: walk_up_find; CLI Cargo.toml; `run_permissions.rs` and `scaffold_runway.rs` public child patterns | Actual source/API/preservation baseline |
| Required-section | Source Makefile: test/test-rust/fresh-artifacts/test-suite/test-docs, lint, check, check-deps and check-cited-paths | Real gates, prerequisites and generated-output ownership |
| Conditional | Resolved Clap 4.6.1 / builder 4.6.0 / derive 4.6.1 sources for changed parse/builder calls; any additional domain chapter before affected behavior | Verify exact APIs and escape semantics, never plausible signatures |
| Reference-only | Project08 initial/Rust/workflow/canonical research notes; unselected future provider examples | Provenance, not an alternative current schema or assignment |

Load complete required text/sections; recover any tool truncation in contiguous
chunks. Record loaded extents and source identities, missing inputs and
conditional applicability in `artifacts/execution-notes.md` (or an existing
equivalent execution log). Then write a brief source/row-cited contract readback:
scope, preservation, versioned data/argv/context, failure isolation, no provider
effects during catalogue reads, permission distinction and review gates.
File existence/hashes/grep headings alone do not establish reading. Resolve
missing or conflicting inputs before edits. Coherent preflight permits execution
under the Operator's assignment; it does not require another routine approval.

## Implementation spine

Follow the slice plan's eight-step recipe and exact contract. In particular:

1. Add a binary-private plugin module with validated names/specs, typed errors,
   explicit-cwd catalogue discovery and deterministic diagnostics. The v1 schema
   is a registration array under `lykn.plugins`, separate from core typed config.
2. Collect actual core names/aliases from the built Clap definition. Duplicate
   array names disable all claimants; bad entries do not block valid unrelated
   entries or core operations. No hardcoded reserved list or last-wins map.
3. Add core `plugin list` and external `Vec<OsString>` capture. Keep derive
   core parsing, a core-only fallback clone for unknown input/suggestions, and
   read-only metadata help. Do not route recognized core parse errors externally.
4. Launch the resolved explicit program with prefix args then untouched native
   tail, root cwd, inherited I/O and exact host/context variables. No PATH
   discovery, shell, auto-build, retries or implicit flags. Map statuses/errors
   as specified, including child 17 and config 2. Keep `--` core escape checks.
5. Build real Lykn process specimens with the actual test CLI, consume them
   through a separate project, and exercise the contract/failure controls.
   Update the three allowed user-documentation surfaces to match delivered scope.

Private helper names and equivalent local code structure are discretion;
schema, behaviors, lifecycle scope and oracles are not. Synchronous process
execution is sufficient. Do not add a public Rust SDK, async framework, runtime
VM or dependency. Do not implement `plugin create`/source adapters/package
installation here or opportunistically repair generic publishing/compiler gaps.

## Lykn-first implementation/evidence policy

Research/helper/script/orchestration/validator/evidence-processing/JSON and
command-construction programs authored for this work must be Lykn. Native Rust
product and integration-test harness code remains Rust; independent process
specimens are `.lykn`, compiled by the actual CLI. No handwritten JS/Node,
Python, Ruby, Fennel or shell-script logic substitutes for those specimens.
No Python execution is permitted; there is no temporary parity exception.
Direct native CLI invocation/simple filesystem lifecycle is allowed. Generated
JS and other output stays under owned ignored `target/` paths. Do not repurpose
HOME/system variables, broaden permissions, or inject safety-bypass options.

## Test oracles and validation

Use every setup/action/result in the slice plan and ledger, including:

- Nested cwd; actual context host/path/name/version; exact spaced/Unicode/flag/
  separator/metacharacter arguments; real stdout/stderr and child 17.
- Validated positive catalogue sentinel before proving help/list non-execution.
- Duplicate/core/escaped-core/invalid-compile controls and normal core success;
  unknown `test:unit` keeps the `test` suggestion, exit 2.
- Unrelated invalid metadata leaves valid providers available; core version
  remains quiet/0; list reports diagnostics/2. Missing executable is failure.
- Broken consumer source does not block the already compiled provider. Deno
  absence fails the required live witness clearly, never a success/skip.

From the assigned source root, run:

```sh
cargo test --locked --offline -p lykn-cli --bin lykn
cargo test --locked --offline -p lykn-cli --test plugins_executable
cargo test --locked --offline -p lykn-cli --test run_permissions
make check
```

The full gate already includes doc tests. Inspect developer-tool provisioning
effects of `check-deps` and use actual tool permissions; do not alter/skip gates
or broaden flags to get green. Baseline planning observed only binary unit tests
(194 passed); it does not establish a passing full baseline. Record failures,
warnings, selected counts, unavailable checks and retained retry observations.
After the scoped source commit run `make check-cited-paths` again because that
checker resolves committed HEAD. Review any snapshots manually, never auto-accept.

## Commit, return and stop contract

When assigned, make a local source commit only for the allowed changed paths,
using an explicit path list with `git commit --only`. Include both contiguous
trailers:

```text
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>
```

Do not push, publish, release, merge planning/source, propagate to other release
branches or trigger remote CI. Source commit is a reviewable candidate, not
independent acceptance. The assigned source home permits local authoring; it is
not authority to ship.

Write the actual closing report with all nine ledger rows, evidence strength,
source commit/path list, command results, intake readback pointer, artifact
inventory, scope-versus-delivery and remaining findings. Leave attested rows
open until CDC reproduction. Commit only this slice's changed ledger, execution
assignment-history/notes, closing report and named evidence paths with explicit
paths and the same trailers; identify that planning commit in the return.

Return this assignment identity, source/planning commit IDs, exact paths,
validation counts and a concise readiness report directly to CDC. Explicitly
return source/planning mutation ownership. Do not create cdc-verification.md.
If consequential design/API drift, an unowned input, a failing prerequisite or
a required unavailable check prevents delivery, retain evidence and report the
exact held rows/decision; do not invent success or silently extend into another
project. No additional research spike or fix-loop beyond five iterations is
authorized by this prompt.
