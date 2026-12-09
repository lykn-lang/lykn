# CC assignment — Project08 / Arc01 / Slice02

Issued 2026-12-08 after independent S01 acceptance. Execute this initial S02
assignment and return to CDC /root/cdc_arc01. Matching slice-plan history marks
it current; initial corrections used0/5. Preserve this prompt after issue;
later changes require a numbered follow-up. No S03 advancement is authorized
until S02 independent acceptance.

## Outcome, authority and source

Implement the local lykn-project adapter specified in slice-plan.md. A real
consumer invokes a separately owned Lykn tool by public export, prepares only
its provider project, and preserves own config/lock/permissions plus consumer
cwd/context. Source edits and preparation failure cannot run stale output.

Operator-authorized Autonomous Mode, endpoint Arc01. Requested CC OpenAI
gpt-6-luna/high; CDC /root/cdc_arc01 OpenAI gpt-6.1-sol/high; no fallback.
Source: /Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x on dedicated
codex/cli-plugins-local at accepted S01 revision
3d3a9febf46183f832befccb15eb12db610a0407, clean before dispatch.
Planning: /Users/oubiwann/lab/lykn/lang/.worktrees/planning on planning.
Revalidate exact source/assignment/status and protected changes before writes.
No merge/push/publication/release/remote CI/propagation or later-arc work.

## Permitted mutations

At issue CC owns source/index plus only this slice's ledger, execution status,
artifacts/execution-notes.md and closing-report.md. CDC suspends planning writes
unless a serial ownership handoff is acknowledged. Source allowlist:

- crates/lykn-cli/src/main.rs and crates/lykn-cli/src/plugins.rs
- new crates/lykn-cli/tests/plugins_project.rs
- new crates/lykn-cli/tests/fixtures/plugins/project-main.lykn
- new crates/lykn-cli/tests/fixtures/plugins/project-helper.lykn
- new crates/lykn-cli/tests/fixtures/plugins/project-read.lykn
- README.md, docs/guides/15-lykn-cli.md and skills/lykn/SKILL.md

Read/reuse existing exit-17 and executable specimens/tests; do not weaken them.
No new dependency/lock/toolchain/config-library/compiler/stager/instruction edits
or unrelated refactor. Explain a needed additional path to CDC before editing.
No self-authored independent verdict, parent-plan change or next-slice dispatch.

## Required-reading manifest and intake

Load complete extents in order, recovering truncation. Record source identities,
loaded ranges, conditional applicability and a concise source/row-cited contract
readback in artifacts/execution-notes.md before dependent edits. Hashes/receipts
are not semantic reading or behavioral evidence. Resolve missing/conflicting
inputs; coherent intake permits implementation under existing authority.

| Category | Exact input/extent | Purpose |
|---|---|---|
| Required-full | This prompt, slice-plan.md, ledger.md | Current schema/recipe, nine rows and all oracles |
| Required-full | Source/planning/project AGENTS.md | Ownership, Lykn-first language, Git and gate policies |
| Required-section | Project plan: current authority, requirements/DoD, roadmap/workflow; Arc01 plan/ledger in full | Adopted direction, actual endpoint and composition obligations |
| Required-section | plugin-contract.md: Product boundary; Core ownership/failure isolation; Invocation v1; Local Lykn direction; later-scope decisions | Shared contract; detailed S02 plan resolves the local adapter only |
| Required-section | Accepted S01 CDC review/closing report and corrected source identity | Inherited behavior/evidence and remaining lifecycle boundary |
| Required-section | Installed collaboration-framework roles/Two-Contributor/Autonomous; engineering-methods intake; work-verification ledger/evidence/row-closure; testing discipline/gates; rust-guidelines CLI-10, EH-04, AP-02/AP-09 | Named installed skills, failure discipline and meaningful native checks |
| Required-section | Source philosophy: principles/implications and Decided design question6; repository Lykn skill Before You Do Anything, modules/CLI and relevant source syntax | Source-only/CLI-only authoring, root import ownership and valid Lykn specimens |
| Required-full | Actual source plugins.rs | Existing validated catalogue/launch boundary being extended |
| Required-section | main.rs RunRuntime/deno_args, dispatch/parser, cmd_build/cmd_run; config.rs ProjectConfig/PackageConfig/workspace/short_name/overlay functions; dist.rs build_project/compile_lykn_sources; existing run_permissions/scaffold_runway public patterns | Actual cwd-sensitive build/config behavior and preservation |
| Required-section | Source Makefile focused/test/fresh-artifacts/check/check-deps/citations; pinned Clap wrapper/reset APIs when changed | Real gates, side effects and exact parser API |

## Implementation spine

Follow slice-plan's binding schema, ordered preparation sequence, config/lock
policy and discriminating tests. The private names below are local discretion;
observable schema, trust, ownership, failure and argv policies are binding.

1. Generalize validated private provider values to Executable/LyknProject enum.
   Decode new structural metadata without opening the provider; retain shared
   core census/duplicate/error isolation and executable behavior unchanged.
2. Validate consumer runtimeArgs with a help/version-disabled private Clap
   wrapper flattening existing RunRuntime. Retain only normalized deno_args.
   Reject arbitrary config/lock/-P/watch/script injection, with indexed disabled
   entry diagnostics and valid-unrelated isolation.
3. Validate context before preparation. Resolve exact provider project.json,
   unique package/public export and safe built target; source exports .lykn/.lyk
   map to .js, explicit .js works too. No mod/file fallback or registry route.
   Reject canonical provider root equal to consumer root before building; this
   separate-project increment does not implement same-workspace convenience.
4. Self-spawn actual current_exe build in provider cwd; wait/check it. On failure
   report command/stage and never run stale output. Do not call cwd-sensitive
   builder/config routines from consumer cwd or add selective compiler APIs.
5. Assemble internal Deno runtime with explicit unmoved provider config, provider
   lock and optional provider-owned overlay import map; consumer cwd/context and
   exact tail remain. Normalize only explicit consumer runtime flags. Preserve
   inherited I/O and numeric runtime exits; configuration2 vs execution1 named
   errors are returned to the existing executable boundary, without panic.
6. Add real multi-file provider/poisoned broken consumer harness and three Lykn
   specimens. Implement every concrete setup/action/result in slice-plan and
   ledger, including source update then failure/no-stale-output, own imports/
   overlay/lock, scoped permission allow/deny, metadata non-preparation, public
   export discrimination and cross-kind ownership controls. Update three docs.

No package installer, dependency activation/local tool-resolution override,
plugin create, REPL, compiler repair, new SDK/dependency or signal supervisor.
Existing whole-provider build is intentional; runtime grants do not constrain
trusted compiler/macro evaluation. Return disagreements before dependent work.

## Lykn-first policy and gates

Authored helper/probe/script/orchestration/validation/evidence-processing/JSON
and command-construction logic must be Lykn. Native product/test harness Rust
remains Rust; specimens are .lykn. No handwritten JS/Node, Python, Ruby/Fennel
or shell helper logic. No Python execution is permitted; no parity exception.
Direct native CLI/simple lifecycle is allowed. Generated output stays under
owned ignored target paths. Do not repurpose HOME/system variables or inject
implicit permissions, retries, force/skip/noverify/allowdirty bypasses.

Run from source, completing source/test self-review before the full gate:

    cargo test --locked --offline -p lykn-cli --bin lykn
    cargo test --locked --offline -p lykn-cli --test plugins_project
    cargo test --locked --offline -p lykn-cli --test plugins_executable
    cargo test --locked --offline -p lykn-cli --test run_permissions
    cargo test --locked --offline -p lykn-cli --test scaffold_runway
    make check

Use needed narrow tool permission for existing isolated macro caches fetching
pinned astring1.9.0. Do not skip or weaken check-deps/full gate; docs are already
included. Preserve real counts, failures, warnings/unrun checks. After scoped
source commit rerun make check-cited-paths on committed HEAD. No snapshot
auto-acceptance. Fixture Deno absence is a clear failure, not a silent skip.

## Commit and return

Use git commit --only with explicit changed paths for source and allowed
planning evidence separately. Include contiguous trailers on both:

    Co-authored-by: Codex <noreply@openai.com>
    Co-authored-by: Billo AI <ai-engineering@billo.systems>

Return exact candidate/source and planning commits, all nine row dispositions
with attested evidence, command exits/counts, meaningful failure/retry history,
intake/readback pointer, artifact inventory and scope-vs-delivery bubble-up.
Keep ledgers open for CDC independent review; write no cdc-verification.md.
Explicitly return source/planning mutation ownership. No S03 advancement until
CDC accepts S02. Five correction iterations maximum; do not reset the budget
or weaken acceptance if a real gate blocks.
