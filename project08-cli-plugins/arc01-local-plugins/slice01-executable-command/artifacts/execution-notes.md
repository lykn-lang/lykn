# Slice01 execution notes

## Intake and stable inputs

Assignment identity: Project08 / Arc01 / Slice01, initial implementation pass in the preserved `cc-prompt.md`; assignment issued 2026-12-08, corrections 0/5. The prompt, sibling plan, and nine-row ledger were read in full from planning commit `db998fb0fdcb0fd05e531fff2d2ed218d5b857bc`. The project and arc assignments are active under the recorded Operator authorization. Before edits, the source checkout was revalidated clean on `codex/cli-plugins-local` at `82f1b65b92529979afd6c624183912ca31453927`; the planning checkout was clean on `planning` at `db998fb0fdcb0fd05e531fff2d2ed218d5b857bc`.

Required instructions read: source-root `AGENTS.md`; planning-root `AGENTS.md`; Project08 `AGENTS.md`. No slice-directory `AGENTS.md` exists. Their homes, dedicated branch policy, source-first/Lykn policy, explicit-path commits, evidence and no-remote-action constraints are applied here.

Required planning extents read: Project08 `project-plan.md` current authority/source, requirements/DoD, scope/roadmap, workflow/evidence; Arc01 `arc-plan.md` and ledger in full; `artifacts/plugin-contract.md` sections Authority and source, Product boundary and sequencing, Slice01 binding schema, Core ownership and failure isolation, Invocation contract v1, and Explicit later-scope decisions. Reference-only research was not used to alter the assignment.

Required installed skill extents read through the session skill catalogue: collaboration-framework role/shared-invariant and Two-Contributor guidance; engineering-methodology Autonomous Mode; agent-coordination context-packet and result-integration rules (the prompt's named `02-contributor-packets` is supplied in this installation as `02-context-packets.md`); work-verification ledger discipline, evidence strength, row closure, silent-drop and independent-verification guides; testing discipline and validation gates; rust-guidelines CLI argument parsing, CLI error handling, `CLI-10`, `EH-04`, `AP-02`, `AP-09`, and `TR-15`. No missing skill remains. These rules make this implementation return attested, leave row acceptance to CDC, and require actual child-process witnesses and exact gate reporting.

Required source extents read from the assigned source baseline: `docs/philosophy.md` full; `skills/lykn/SKILL.md` full; `crates/lykn-cli/src/main.rs` CLI types, core command variants, `main`, config discovery, run wrappers and parser tests; `crates/lykn-cli/src/config.rs` project config/error/read path; `crates/lykn-cli/src/util.rs::walk_up_find`; CLI `Cargo.toml`; `tests/run_permissions.rs` process/fixture patterns and `tests/scaffold_runway.rs` public-child patterns; Makefile targets `test`, `test-rust`, `test-suite`, `test-docs`, `lint`, `check`, `check-deps`, and `check-cited-paths`. The build already has Clap derive, Serde/JSON and thiserror; no dependency change is indicated. Makefile `check-deps` may provision `cargo-binstall` and `cargo-outdated` and then query outdated dependencies; inspect current availability before `make check`.

Conditional input: resolved Clap 4.6.1 / builder 4.6.0 / derive 4.6.1 sources were inspected before changing parser calls. `CommandFactory`/`FromArgMatches`, external-subcommand derive, `allow_external_subcommands(false)`, `get_all_aliases`, built command traversal, and `render_help` were checked in the pinned crate source. Clap documents that a built-in after the root `--` is deliberately captured as external; the fallback now consumes that escape marker and reparses the remaining original arguments through core derive parsing, preserving built-in help/validation while preventing plugin dispatch. No Python execution is permitted; no exception applies.

## Contract readback

- **Scope and preservation:** deliver the Slice01 executable adapter plus `plugin list`, static root metadata help, live Lykn process witnesses, and the three named public-doc updates. Keep source on the dedicated task branch and planning evidence in this slice. Do not alter core typed config, dependencies, compiler/package behavior, or later provider/lifecycle scope. Preserve ordinary Clap-owned core parsing and existing run-permission behavior. (Prompt “Outcome and contract”, “Worktrees, ownership and mutation scope”, “Implementation spine”; slice plan “User outcome and scope”; ledger S01-01/02/06/07.)
- **Versioned data and argv/context:** read `lykn.plugins` independently as version 1, with an array that preserves duplicate claims. Accept only explicit executable entries; names are lowercase command identifiers, summaries single-line, and program is rooted at the consumer project. Prefix config args precede the native `OsString` tail. Child cwd is the project root. Context JSON has exactly `version`, `command`, `projectRoot`, `invocationCwd`, and `lyknExecutable`; `LYKN` is the actual host `current_exe`. Paths must encode losslessly as absolute UTF-8 before spawn. (Contract “Slice01 binding schema” and “Invocation contract v1”; ledger S01-01/04.)
- **Ownership and failure isolation:** derive reserved names/aliases from the actual Clap tree, including `help`, and protect the core `plugin` command. Duplicate claims disable all claimants; malformed entries are isolated; valid unrelated providers survive. A malformed plugin namespace cannot break `--version` or core commands. Unknown names return to the core-only parser on original argv so suggestions remain; invalid recognized-core arguments never dispatch externally. (Contract “Core ownership and failure isolation”; ledger S01-02/03/05.)
- **Catalogue and permission boundary:** root help and `plugin list` inspect metadata only; they do not stat, spawn, build, or fetch provider programs. Diagnostics accompany help/list; list exits 2 on catalogue errors while valid entries remain listed. The child inherits normal I/O/environment with only host-owned `LYKN` and `LYKN_PLUGIN_CONTEXT` overridden. No shell, PATH lookup, automatic `-A`, retry, or auto-build. Numeric child statuses, including 17, propagate; dispatch/config failures are 2 and spawn/wait/abnormal termination failures are 1. (Contract “Core ownership and failure isolation” and “Invocation contract v1”; ledger S01-03/05.)
- **Review gates:** run the focused binary, plugin integration and run-permission suites, then canonical `make check`; after the scoped source commit rerun `make check-cited-paths` because it resolves committed HEAD. Record each command's counts, warnings, failures and unavailable checks. All nine ledger rows remain open pending independent CDC reproduction; this record and implementation claims are attested only. (Prompt “Test oracles and validation”, “Commit, return and stop contract”; slice plan “Validation, return and readiness”; ledger S01-01 through S01-09.)

## Current execution state

CDC's recorded preparation baseline is 194/194 passing binary unit tests on source commit `82f1b65b92529979afd6c624183912ca31453927`; it is not a full-check or plugin witness.

## First implementation observations

- Initial `cargo test --locked --offline -p lykn-cli --bin lykn` compile failed before executing tests: missing explicit lifetime in `context_path` and use-after-move of Clap's consuming `allow_external_subcommands(false)` builder. Both were corrected; rerun passed 198/198, 0 failed/ignored/filtered.
- Initial `cargo test --locked --offline -p lykn-cli --test plugins_executable` ran 4 tests: 3 passed and `duplicates_core_collisions_escape_and_unknown_suggestions_are_safe` failed at `lykn -- build --help`. The first fallback emitted `escaped core command did not resolve through the external parser`, exit 2; changing to dispatch the reparsed core form exposed a stack overflow because Clap reconstructed the external variant for that escaped form. The final fallback retains the core-only Clap attempt and rejects any external variant left in its matches, so the escape cannot recurse or reach a provider. Rerun passed 4/4; this initial result remains an observed, repaired failure, not a lost pass-only history.
- The live plugin integration passed 4/4 with Deno executing real providers; exact tail argv, context JSON, cwd, stdout/stderr, child status 17, and the sentinel's positive-control/no-side-effect checks were observed. The existing `run_permissions` integration later passed 16/16.
- First canonical `make check` attempt: `check-deps`, committed-citation scan (64 documents; 601 historical citations accepted), and release build passed; Clippy failed with seven `needless_borrow` findings in the new integration argv and one at the plugin launch call. Only those redundant borrows were removed.
- Second canonical `make check` attempt: dependency, citation, release build, Clippy, format, Lykn syntax/lint, and 200 binary unit tests passed. Rust integration tests then hit four existing `binding_scan_shadows_macros` failures because Deno's isolated test caches could not resolve `registry.npmjs.org` for pinned `astring@1.9.0` under the default network-restricted sandbox. This failure was preserved; no test was skipped or weakened.
- The exact canonical command was rerun with narrow network permission for the required isolated Deno fetch. It passed dependency check, citation check (64 documents/601 historical citations), release build, Clippy, format, Lykn syntax, Lykn source lint (188 files), the full Rust workspace, full JS/Lykn suite, and documentation tests (482 passed, 0 failed). It ended with `✓ All checks passed (build + lint + test)`. `cargo-binstall`, `cargo-outdated` and Deno were already installed, so Make provisioned no developer tool. `cargo outdated` printed later upstream versions but the repository target reported all dependencies up to date under its compatible-version check.
- After adding the generated-help collision assertion, the final candidate repeated the same escalated canonical `make check` and again ended with `✓ All checks passed (build + lint + test)`; documentation again reported 482 passed, 0 failed. No tests were reported ignored. The focused final counts are binary suite 200 passed/0 failed/ignored/filtered, plugin live integration 4 passed/0 failed, and existing run-permission integration 16 passed/0 failed. The final plugin run used the actual Deno-backed child process; no Deno absence or skip occurred.

## Source candidate and committed citation check

The source candidate was committed on `codex/cli-plugins-local` as `2d8de1b3d5560fb9c5d8bfcd9a9482d94c258b61` (`feat(cli): add executable plugin commands`) using an explicit nine-path `git commit --only`; the two required coauthor trailers are contiguous. The source worktree is clean at that commit. After commit, `make check-cited-paths` passed on committed HEAD (64 documents; 601 historical citations accepted). This is a local review candidate only; CDC review and independent row reproduction remain open.

## CDC preliminary finding before handback

CDC reported a preliminary independent check against the candidate: invoking
`target/debug/lykn test:unit` loses Clap's expected `test` suggestion and emits
the custom external-command escape diagnostic instead. CC's own integration
assertion used `stderr.contains("test")`, which was vacuous because the custom
diagnostic itself includes the string `test`. The test's 4/4 pass therefore
does not establish the unknown-command suggestion requirement. This finding
was received from CDC and was not independently reproduced by CC; no source
patch is made in this return. S01-02 remains open and awaits a preserved
iteration01 assignment.

## Correction iteration01 intake and contract readback

Issued assignment: `cc-prompt-iteration01.md`, correction 1 of 5, at planning
commit `bbe855b421b2360a54576b8bc544a0780893b2d9`. It retains the initial
`cc-prompt.md` contract and reports predecessor source candidate
`2d8de1b3d5560fb9c5d8bfcd9a9482d94c258b61` and planning return
`09d13f6a707cbc2d510d9abf0a6c2aeff2a71a45`. The source home revalidated clean
on `codex/cli-plugins-local` at the predecessor; planning is on `planning` at
the issued assignment commit. The parent review `cdc-verification.md` was read
in full: it independently reproduced focused counts 200/4/16 and reported
F01 lost Clap suggestions, F02 selected-invalid diagnostics/order, F03 weak
cwd/workspace/no-project controls, and F04 Unix-only test code without cfg.

Loaded extents: this correction prompt, complete Slice01 plan and nine-row
ledger, complete CDC review, project/arc authority and repository/project
instructions; the initial prompt's source allowlist, Lykn-first, gate and
return requirements; contract sections “Slice01 binding schema”, “Core
ownership and failure isolation”, and “Invocation contract v1”; predecessor
closing report and all existing execution notes. Reviewed source `main.rs`
parse/dispatch/core-census path; `plugins.rs` discovery, parse-entry and tests;
the complete executable integration harness and all three Lykn specimens.
The changed public docs remain the README, CLI guide and repository skill; no
doc behavior claim is being expanded in this correction.

Routed skills used: collaboration-framework plus the engineering-methods
Roles, Two-Contributor and Autonomous sections; work-verification correction
evidence; testing discipline and validation gates; Rust CLI-10, EH-04, AP-02
and AP-09; repository Lykn guidance and the relevant CLI source guide. Skills
were resolved through the active catalog. No alternate helper language or
Python execution is authorized.

Pinned Clap mechanism was checked against builder 4.6.0 source: derive leaves
`external_value_parser` set; `Command::_build` sets
`AllowExternalSubcommands` whenever that parser remains `Some`; setting only
`allow_external_subcommands(false)` is therefore not core-only. The supported
reset is `external_subcommand_value_parser(None::<ValueParser>)` followed by
`allow_external_subcommands(false)`. Core fallback must parse original argv,
including any leading `--`, and let actual Clap core-only errors stand. The
required unknown-name oracle is exit 2, a suggestion phrase plus `test`, and no
custom escape diagnostic (F01; S01-02).

Readback by finding and row: F02 preserves every valid command-name claim,
even when its entry is malformed; all duplicate claimants are disabled, and
entry diagnostics carry source indices in source order while valid unrelated
entries survive (S01-01/03/05). F03 adds actual `Deno.cwd()` observation, makes
the broken source an actual workspace member proven by a failing core build,
and puts the no-project CLI check in an ancestor chain without `project.json`
(S01-04/06). F04 gates the Unix import and non-UTF-8 context test under
`cfg(unix)` without claiming a Windows run (S01-08). Existing schema oracles
need bounded table coverage for missing project/namespace, malformed
containers, version/kind, fields/args, and unknown fields; this is not a
request for a reusable validator or broad mutation census (S01-01).

## Correction iteration01 execution results

Corrected source candidate: `3d3a9febf46183f832befccb15eb12db610a0407` on
`codex/cli-plugins-local`, committed with the four allowed paths and contiguous
coauthor trailers. The commit changes only `crates/lykn-cli/src/main.rs`,
`crates/lykn-cli/src/plugins.rs`,
`crates/lykn-cli/tests/plugins_executable.rs`, and the existing
`crates/lykn-cli/tests/fixtures/plugins/executable-probe.lykn` specimen. No
dependency, lockfile, compiler/config/stager or public-doc paths changed.

F01: core fallback now resets Clap 4.6.0's external value parser using
`None::<ValueParser>` as well as disabling external commands, builds the
definition, and parses the untouched original argv. Its unit check confirms
the built command reports no external parser and capture setting. The live
`lykn test:unit` control exits 2 with Clap's “similar subcommand exists: test”
suggestion and no custom escape diagnostic. Ordinary `build --help` succeeds;
escaped `-- build --help` is rejected by core-only Clap with exit 2 and no
provider side effect. A registered `compile` collision cannot consume invalid
core compile arguments (S01-02).

F02: discovery counts syntactically valid name claims before decoding, then
validates each registration in array order. Invalid entries with valid claimed
names are disabled; duplicate diagnostics identify every source index, and
reserved-name diagnostics are indexed in place. The opposing lexical/index
fixture asserts diagnostic indices `[0,1,2,3,4,4,5]`, duplicate disable-all,
and valid unrelated retention. A bounded schema table covers absent config
and namespace, malformed containers, version/kind, entry/name/summary/program/
args and unknown namespace/entry/provider fields. The actual selected
`broken-entry` control exits 2 with its indexed validation message; it does not
fall through as an unknown command or spawn a provider (S01-01/03/05).

F03: the real Deno probe now prints `Deno.cwd()` and asserts it equals the
consumer root while the exact five-field v1 context continues to distinguish
the nested invocation cwd. The consumer declares `packages/app` with a valid
`deno.json` and deliberately invalid `main.lykn`; `lykn build` exits 1 with
that source path, while the precompiled provider and metadata help/list still
work. The no-project help/list control uses an empty system temp directory and
asserts no ancestor has `project.json` (S01-04/06).

F04: the `std::os::unix::ffi::OsStringExt` import and the whole non-UTF-8
context-path test are gated by `cfg(unix)`. No Windows compile/run was done or
claimed (S01-08).

Final focused commands, each exit 0: binary unit suite 203 passed / 0 failed,
ignored or filtered; executable integration suite 4 passed / 0 failed,
ignored or filtered; existing run-permission suite 16 passed / 0 failed,
ignored or filtered. The corrected canonical `make check` passed dependency
check, committed-citation scan, release build, Clippy, format, Lykn syntax,
Lykn source lint (188 files), all Rust workspace tests, full JS/Lykn suite and
documentation tests (482 passed / 0 failed); it ended `All checks passed`.
The first full-gate attempt on the correction candidate stopped at three
Clippy `collapsible_if` findings in the new loop; the conditions were
collapsed without lint suppression and the exact gate reran green. Earlier
focused integration attempts are retained here: first rerun was 2 passed / 2
failed. One failure showed core build correctly found the still-present nested
`packages/app/broken/main.lykn` first (`unterminated list at 1:1`) instead of
the intended package-root witness; the redundant nested invalid file was
removed so only the declared workspace member remains invalid. The other
asserted the old unindexed `command help` wording; it now asserts indexed
`registration 2 (help)`. The next run was 3 passed / 1 failed because the
assertion expected “similar command”, while Clap output was:
`tip: a similar subcommand exists: 'test'`; the oracle now matches that real
suggestion wording and the `test` proposal. Both reran green. No gate/test skip
or weakened assertion was used.
After source commit, `make check-cited-paths` passed on committed HEAD (64
documents; 601 historical citations accepted). Source tree is clean at the
candidate; generated gate outputs are owned ignored `bin/`/`target/` paths.
