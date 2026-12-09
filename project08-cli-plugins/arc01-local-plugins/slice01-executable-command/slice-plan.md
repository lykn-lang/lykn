# Slice01 — invoke an explicitly registered executable command

Status: closed and independently accepted, 2026-12-08, source `3d3a9feb`.
Parent: [Arc01](../arc-plan.md), [project](../../project-plan.md).
Current assignment: [cc-prompt-iteration01.md](cc-prompt-iteration01.md), first
correction following failed CDC review of source 2d8de1b3. Initial prompt remains
preserved. All nine rows are done after corrected independent verification.
Acceptance: [ledger](ledger.md). Contract:
[plugin-contract.md](../../artifacts/plugin-contract.md), the authority for
schema, ownership, context and failure semantics.

Final gate: CDC203/4/16 focused tests, full make check (JS/Lykn1578 with67
steps; docs482), committed citations64/601. See cdc-verification.md and
cdc-retrospective.md for evidence and learning. One correction of five used.
Source stays on the dedicated task branch; no release/merge/push occurred.

## User outcome and scope

A user adds an executable provider to `project.json`, sees its name/summary in
root help and `lykn plugin list`, and runs `lykn test-plugin test-command`.
The configured program actually receives the intended argv, cwd and host
context, and its ordinary numeric exit is returned. Core commands retain
ownership and normal parsing/error behavior.

In scope: private Rust catalogue/dispatch code; core-owned `plugin list`;
external capture; version-1 executable registration; diagnostics and context;
live process tests using compiled Lykn fixtures; public command guidance.
No local source auto-build kind, package installer, dependency activation,
source link redesign, scaffold/create implementation, REPL, compiler semantics,
custom signal supervision, new VM/SDK, new dependencies or release operations.
Those exclusions assign work to later existing roadmap entries rather than
closing their parent requirements.

## Source/ownership and gates

Duncan selected release/0.6.x lineage at
`82f1b65b92529979afd6c624183912ca31453927` and subsequently authorized the
whole Arc01 in Autonomous Mode. The clean existing `lang/.worktrees/0.6.x`
checkout was switched to dedicated branch `codex/cli-plugins-local` before
source mutation; the release branch remains unchanged. Recheck branch/status
before edits. Do not move to main or an unintegrated compiler task branch.
Planning stays on planning. CC requested OpenAI gpt-6-luna/high; CDC requested
OpenAI gpt-6.1-sol/high; no fallback. CC owns the task source and this slice's
allowed planning evidence/return paths during implementation; CDC suspends
planning mutations until explicit return. CDC independently reviews afterward
in cdc-verification.md and writes the closing retrospective. No source/planning
merge, push, release, remote CI or propagation is authorized.

## Actual baseline and facilities

- `crates/lykn-cli/src/main.rs`: `Cli`/`Commands`, `main` static dispatch,
  `find_config_in`, `cmd_run`, `RunRuntime`, existing binary unit tests.
- `src/config.rs`: typed core config deliberately ignores unknown plugin
  metadata today. Do not extend its typed fields in a way that makes malformed
  plugin metadata break ordinary core config reads.
- `src/util.rs::walk_up_find(start, predicate)` is explicit-root discovery;
  its closure takes `&Path`. Use it instead of mutating process cwd in tests.
- `Cargo.toml` already supplies Clap derive, Serde/json and thiserror; no
  dependency/lock/toolchain changes are needed.
- Resolved Clap 4.6.1 uses builder 4.6.0/derive 4.6.1. The parser collects the
  external command's remaining raw values, while an initial `--` can escape a
  built-in into external capture. Both routes need behavioral checks.
- Existing `tests/run_permissions.rs` compiles Lykn process specimens using
  `CARGO_BIN_EXE_lykn`; `tests/scaffold_runway.rs` demonstrates normal public
  child commands and fresh source behavior. Reuse the approach, not shell/JS
  helper programs or a test-only product registration backdoor.

Observed preparation check: native binary unit suite at source82 passed 194/194
with `cargo test --locked --offline -p lykn-cli --bin lykn`, exit 0. No full
`make check`, new provider test or cross-platform witness was run by CDC here.

## Consequential decisions

Contract sections “Slice01 binding schema”, “Core ownership and failure
isolation”, and “Invocation contract v1” are binding behavior adopted by the
Operator's implementation request.
Keep the registration array (duplicate visibility), actual parser name/alias
census, separate typed plugin reads, native argv and selective error isolation.
Do not replace them with last-wins maps, a hardcoded core-name list, shell
execution, a catch-all parse-error fallback or consumer-wide builds.

Private struct/function names below are recommended; equivalent private names
are local discretion. Changing schema, output/status/context or ownership
policies returns to CDC/Operator before dependent implementation.

## Recommended implementation recipe

1. Add binary-private `src/plugins.rs`, declared by `mod plugins;` in main.
   It is not a new public Rust plugin SDK and need not be exported from lib.rs.
   Model validated command names with a private-field newtype. Model executable
   specs, resolved paths, catalogue and typed errors. Keep parsing records
   separate from validated values. Do not expose invalid constructible states.
2. Implement `discover(cwd: &Path, reserved: &BTreeSet<String>) -> Discovery`.
   Walk up for `project.json`; no root means an empty catalogue. Read only
   `lykn.plugins`, validate container version/array and decode each entry.
   Count every extracted name before accepting candidates, so duplicate
   claims are disabled even if one also has an invalid provider. Validate
   fields/names/summaries, resolve explicit program paths without stat/spawn,
   preserve unrelated valid registrations, and retain indexed diagnostics.
   Store valid commands sorted by name; diagnostics retain stable source order.
3. `Discovery` exposes internal lookup, formatted catalogue/help and diagnostics
   without executable access. Recommended typed errors cover config I/O/JSON,
   unsupported version/provider, invalid entry/name/summary/path, duplicate,
   reserved name, context encoding, spawn and wait. Include path/command/index
   where relevant. Use existing thiserror; no new anyhow dependency required.
4. Add `Plugin { command: PluginCommands }` with `PluginCommands::List`, and
   `#[command(external_subcommand)] External(Vec<OsString>)` to `Commands`.
   Build the Clap command definition, including generated help, then collect
   core names and all aliases. Keep a core-only clone with external capture
   disabled for unknown-command fallback. This avoids losing Clap suggestions.
5. Replace only root parsing/wiring as necessary. Capture the original native
   argv once. Add sorted catalogue text to root help using the builder/derive
   bridge (`CommandFactory`/`FromArgMatches`) while retaining core derive
   parsing. Appending a formatted help suffix avoids requiring owned dynamic
   command names or a new Clap feature. Catalogue diagnostics appear on root
   help/list, never make core `--version` or a recognized core command fail.
   Retain existing `lykn help <core>` and its errors. Extension help in this
   increment is `lykn NAME --help`, forwarded to that provider.
6. For `External`, extract name/tail, recheck the reserved set, inspect any
   disabled-name diagnostic, then resolve exact valid registration. Reparse
   original argv through the core-only parser for a truly unknown name or
   escaped core-name input; never spawn there. No fuzzy or PATH fallback.
   Valid registrations may run despite unrelated catalogue-entry errors.
7. Construct a v1 context from the actual root/invocation cwd/current_exe.
   Serialize paths losslessly or return the named encoding error. Implement
   `launch(spec, context, tail: &[OsString]) -> Result<ExitStatus, PluginError>`
   with `std::process::Command`: resolved program; configured prefix then
   native tail; consumer-root cwd; inherited I/O/env with `LYKN` and
   `LYKN_PLUGIN_CONTEXT` overwritten. No shell, implicit flags or compilation.
   Return statuses/errors to main; apply the contract's 0/17/1/2 policies.
8. Add unit validation/argv-construction tests and public integration tests.
   Update README's command reference, `docs/guides/15-lykn-cli.md` and the
   repository Lykn skill's CLI section with actual Slice01 examples/limits.
   Document explicit executable trust, configured paths, context, provider
   help, list diagnostics and numeric status handling. Do not advertise later
   `plugin create` or source auto-build as implemented.

Do not hold a parsed JSON borrow across mutation; own validated strings/paths.
Keep root discovery and launch assembly independently testable without global
cwd changes. Synchronous process execution fits one selected CLI command; no
async/trait hierarchy or VM is needed. No performance benchmark is promised:
one upward root walk, one metadata read/validation and zero provider execution
for catalogue operations are the observable preparation constraints.

## Live witnesses and discriminating tests

Create Lykn specimens under `tests/fixtures/plugins/`, not handwritten JS:

- Probe: print `PLUGIN_CHILD`, `PLUGIN_DIAG` on stderr, JSON `Deno:args`, and
  the `LYKN_PLUGIN_CONTEXT` environment value. Direct forms already used by
  source tests include `(console:log ...)`, `(console:error ...)`,
  `(JSON:stringify Deno:args)` and `(Deno:env:get "LYKN_PLUGIN_CONTEXT")`.
- Exit control: `(Deno:exit 17)`.
- Catalogue sentinel: write `executed` to an explicitly supplied fixture-owned
  target path using the same surface form as `run_permissions.rs::WRITE`.
  Give this specimen an explicit scoped write flag in its configured prefix.

Rust integration tests compile those source fixtures with the actual test CLI
into a unique ignored `target/lykn/plugin-tests/<temp>/provider/target/` home.
Create a separate consumer config pointing its executable provider at that
same real CLI with explicit prefix args `run`, `--no-prompt`,
`--allow-env=LYKN_PLUGIN_CONTEXT,LYKN`, and the absolute generated probe module.
Those are fixture-authored explicit runtime flags, not new automatic grants.
Use the installed Deno; missing Deno fails this required witness clearly rather
than becoming a silent skip. Do not repurpose HOME or other system variables.
Give generated files their own target subdirectories and preserve evidence on
failure before removing only fixture-owned temp output.

The generated module route bypasses `cmd_run` source auto-building, so a broken
consumer source file can prove that the executable adapter does not compile it.
The child is a real process and no test-only registrar or canned output exists.

Tests must assert:

- Invocation from nested consumer cwd reports consumer root and original cwd
  separately, actual host binary identity, version 1 and selected name.
- Tail `test-command`, a spaced string, Unicode, `--help`, `--allow-all`, `--`
  and a shell-metacharacter string arrives as exact elements, with no injected
  permission grant or shell-created sentinel file. The prefix is separate.
- Actual stdout/stderr markers and numeric child exit 17 are observed. Missing
  executable reports a spawn failure, not success. Context errors precede spawn.
- Root help/list reads metadata but cannot execute the side-effect sentinel
  provider. First invoke that same valid provider as a positive control, verify
  its marker, remove only that fixture-owned marker, then prove help/list leave
  it absent. Help includes sorted valid names; version stays 0/quiet with invalid
  plugin metadata. List diagnoses errors and exits 2 while listing valid entries.
- Duplicate names disable both, core conflict leaves core usable, unrelated
  invalid entry does not block a valid provider, no project remains normal.
- `lykn -- build` cannot invoke a configured core-name collision; invalid
  `lykn compile` arguments cannot invoke a similarly named provider. Unknown
  `lykn test:unit` still offers Clap's `test` suggestion and exits 2.
- Existing core/run permission behavior survives. A Unix-only structural native
  argv test may inspect `Command::get_args` with non-UTF-8 bytes; distinguish
  this from the live Deno UTF-8 argv witness and test path encoding rejection.

The [slice ledger](ledger.md) maps these oracles to rows and plausible wrong
implementations. No new reusable validator framework, giant mutation census or
coverage percentage target is needed.

## Domain guidance applied

| Guide sections | Applied decision and proof |
|---|---|
| Rust CLI `CLI-10` (SHOULD), pinned Clap external/derive APIs | Retain enum core declarations; supplement metadata help and add explicit external variant. Real core-positive/error and escape controls reject routing regressions. |
| Rust error handling `EH-04` (MUST), anti-pattern `AP-09` (AVOID) | Named internal recoverable errors; no production unwrap/panic on user metadata. Invalid config/spawn witnesses assert diagnostics/status. |
| Rust `AP-02` (AVOID), trait guide `TR-15` ownership discussion | Borrow Path/slices, own validated names/paths; avoid unnecessary public dyn/plugin ABI. Context/argv assembly is independent of mutable global cwd. |
| Testing discipline and validation gates / Proportionate Proof | Assert real child output/cwd/argv/status plus credible negative controls. Static config tests alone cannot satisfy invocation. |
| Source philosophy and Lykn skill / Before You Do Anything | All specimen programs are Lykn; generated JS remains under target; public users invoke Lykn. No handwritten JS/Node/Python helper route. |

## Validation, return and readiness

Focused: `cargo test --locked --offline -p lykn-cli --bin lykn`, then
`cargo test --locked --offline -p lykn-cli --test plugins_executable` and
`cargo test --locked --offline -p lykn-cli --test run_permissions`.
Then run canonical `make check` from the source root. It includes full Rust,
JS/Lykn and docs; do not repeat docs separately. Source citation checking reads
committed HEAD: after the scoped source commit, rerun `make check-cited-paths`
so new docs are included. No snapshot auto-acceptance or gate weakening.

Return exact source/planning commits, changed path list, command exits/counts,
row evidence, any warnings/failures/unrun checks and artifact inventory. New
evidence lives in this slice's `artifacts/`; close-set files are written only
when returning actual work. Self-checks are attested; CDC independently reviews.

Author readiness: actual source/helpers, pinned parser APIs and existing tests
were inspected and rechecked by assigned CDC; the first-slice schema/control
flow/errors/oracles above are resolved as the adopted contract. No source
prototype is claimed. Native task branch/HEAD were verified clean at baseline.
Unresolved later provider/package/signal/book designs do not belong in this
slice. The explicit whole-arc request now authorizes direct routine dispatch.

## Assignment history

| Date | Assignment | Predecessor | Reason | State |
|---|---|---|---|---|
| 2026-12-08 | `cc-prompt.md` | none | First usable executable-command increment; amended before first issue for explicit Autonomous Mode | Returned at source 2d8de1b3 / planning 09d13f6a; CDC review failed F01–F04; initial evidence retained |
| 2026-12-08 | `cc-prompt-iteration01.md` | `cc-prompt.md` | Repair actual core-only parsing, selected-invalid diagnostics/order, discriminating process controls and Unix test gating | Accepted at3d3a9feb after independent203/4/16 and full gate; first correction of five |

Correction author readiness: CDC inspected the actual candidate and pinned Clap
builder interaction, independently reproduced focused 200/4/16 passes plus two
failing CLI diagnostics, and supplied exact repair shapes/oracles in iteration01.
No architecture, scope or acceptance amendment is made. The review and assignment
remain separately attributable; CDC authored no product repair.
