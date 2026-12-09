# Slice01 implementation return

Date: 2026-12-08. This is the CC implementation report for the preserved
initial assignment [cc-prompt.md](cc-prompt.md), issued at planning commit
`db998fb0fdcb0fd05e531fff2d2ed218d5b857bc`. Requested role configuration was
OpenAI `gpt-6-luna` / high; no fallback was authorized. This report records
requested settings and does not assert unreported backend identity.

## Candidate and ownership

- Source home: `.worktrees/0.6.x`, branch `codex/cli-plugins-local`.
- Baseline: `82f1b65b92529979afd6c624183912ca31453927`.
- Candidate: `2d8de1b3d5560fb9c5d8bfcd9a9482d94c258b61`, subject
  `feat(cli): add executable plugin commands`.
- Source worktree is clean at the candidate. `release/0.6.x` remains unchanged.
- The local source commit uses `git commit --only` with the nine allowed paths
  listed below and includes both required contiguous coauthor trailers.
- Planning is still on branch `planning` at
  `db998fb0fdcb0fd05e531fff2d2ed218d5b857bc` until this return record, ledger,
  execution notes and assignment-history update are committed separately.

## Scope delivered

The implementation adds a private version-1 executable registry reader that
validates independent metadata without changing `ProjectConfig`; sorts
successful registrations; isolates malformed, duplicate and core-name claims;
and keeps discovery/help/list free of provider execution. The CLI now owns
`plugin list`, displays static root-help summaries, protects core commands,
aliases and generated help, and launches an exact configured executable with prefix args, native tail,
consumer-root cwd and the specified context variables. Numeric child statuses
are returned; launch/wait errors and dispatch/context errors follow the
specified 1/2 split.

One part of the core parser guarantee is not satisfied by this candidate:
unknown-command fallback currently emits a custom diagnostic instead of
Clap's `test` suggestion for `lykn test:unit`. The integration assertion only
checked that stderr contained `test`; that matched the custom diagnostic and
was vacuous. CDC's preliminary independent check identified this defect before
handoff. It remains open for the next preserved correction assignment.

The process fixtures are Lykn source compiled by the actual test CLI into
fixture-owned `target/` directories. The separate consumer has a deliberately
invalid Lykn file, establishing that the executable adapter does not compile
the consumer. The public README, CLI guide and repository skill describe only
explicit executable v1 providers and their permissions, context and limits.

The implementation does not add local Lykn project providers, source
auto-build, package installation, `plugin create`, custom signal supervision,
new dependencies, compiler changes or release operations; those remain in
their assigned later scope. The live process witnesses ran on the current
macOS host. No cross-platform claim is made.

## Changed source paths

1. `crates/lykn-cli/src/main.rs`
2. `crates/lykn-cli/src/plugins.rs`
3. `crates/lykn-cli/tests/plugins_executable.rs`
4. `crates/lykn-cli/tests/fixtures/plugins/executable-probe.lykn`
5. `crates/lykn-cli/tests/fixtures/plugins/exit-17.lykn`
6. `crates/lykn-cli/tests/fixtures/plugins/catalogue-sentinel.lykn`
7. `README.md`
8. `docs/guides/15-lykn-cli.md`
9. `skills/lykn/SKILL.md`

No Cargo manifest, lockfile, toolchain, compiler, permission, scaffold or
unrelated source path changed.

## Validation record

All commands below ran from the assigned source home. The required focused
commands completed successfully on the final candidate:

| Command | Result |
|---|---|
| `cargo test --locked --offline -p lykn-cli --bin lykn` | 200 passed, 0 failed, ignored or filtered. |
| `cargo test --locked --offline -p lykn-cli --test plugins_executable` | 4 passed, 0 failed; real Deno provider processes ran. One assertion is vacuous for Clap's unknown-command suggestion; see S01-02 below. |
| `cargo test --locked --offline -p lykn-cli --test run_permissions` | 16 passed, 0 failed. |
| `make check` (final candidate, narrow network permission for isolated Deno caches) | Passed; ended with `✓ All checks passed (build + lint + test)`. Included dependency check, citation scan, release build, Clippy, format, Lykn syntax/source lint, the full Rust workspace, JS/Lykn suite and docs. Docs reported 482 passed, 0 failed. No tests were reported ignored. |
| `make check-cited-paths` (after source commit) | Passed on committed HEAD: 64 documents, 601 historical citations accepted. |
| `git diff --check` | Passed on source changes before commit. |

`cargo-binstall`, `cargo-outdated` and Deno were already installed, so Make's
dependency target provisioned no tools. `cargo outdated` printed newer
upstream versions, but its compatible-version check returned green. The first
default-sandbox full-gate attempt stopped at Clippy on eight needless borrows;
those were corrected. The next default-sandbox attempt passed lint/build and
200 binary tests, then four existing `binding_scan_shadows_macros` tests failed
to fetch pinned `astring@1.9.0` into isolated temporary Deno caches because
registry DNS was blocked. Both observations are preserved in
[execution-notes.md](artifacts/execution-notes.md). The final exact gate ran
with the narrow registry access required for those existing live tests and
passed; no permission flags, tests or gates were changed.

## Row walk — all CC evidence is attested; rows remain open

| Row | CC disposition and evidence supplied for CDC reproduction |
|---|---|
| S01-01 | **Attested; open.** Unit checks cover absent namespace, nested-root discovery, valid and malformed fields, unsupported kind/version, invalid name/summary/program and relative root resolution. The live consumer invocation starts from nested cwd. See `plugins.rs` tests and `plugins_executable.rs`. |
| S01-02 | **Partial CC attestation; open.** Live checks cover `build` collision, generated `help`, escaped `-- build --help`, duplicate claimants, invalid `compile` arguments and a valid core/plugin path. The `test:unit` assertion is vacuous: it matched the custom diagnostic's word `test` rather than a Clap suggestion. CDC's preliminary independent check reports the CLI emits that diagnostic and loses the required suggestion. No collision sentinel was run. |
| S01-03 | **Attested; open.** The same compiled sentinel first writes its explicit marker as a positive control. After marker removal, root help and `plugin list` leave it absent; help is sorted, diagnostics are listed, unrelated valid provider still runs, and invalid metadata leaves `--version` quiet. |
| S01-04 | **Attested; open.** Actual Deno process reports the exact UTF-8 tail, configured prefix, consumer root, nested invocation cwd, version-1 context and host executable; stdout/stderr and shell-metacharacter non-execution are asserted. A Unix native-argv unit check retains a non-UTF-8 argument byte. |
| S01-05 | **Attested; open.** Actual exit 17 propagates; missing executable returns a launch error; invalid UTF-8 context path is rejected before spawning; dispatch/config diagnostics return 2 and launch errors 1. |
| S01-06 | **Attested; open.** The provider module is compiled separately by the test CLI; the consumer contains invalid Lykn source and the precompiled provider still succeeds. All process specimens are tracked `.lykn`; generated JavaScript is under fixture-owned ignored `target/`. |
| S01-07 | **Attested; open.** README, CLI guide and repository skill document schema, commands, help/list, cwd/context, explicit program path, permissions, statuses and this slice's limits. Canonical docs tests passed within `make check`. |
| S01-08 | **Attested; open.** Focused test counts, the final canonical gate, the post-commit citation gate and earlier failures are retained in this report and execution notes. CDC must independently rerun the claimed checks. |
| S01-09 | **Attested; open.** Exact source candidate, nine-path scope, assignment intake/readback, validation history and artifact inventory are named here. Planning commit ID will be recorded after the serial planning commit. CDC must inspect and reproduce before changing any row to `done`. |

No row is independently verified or accepted by CC. S01-02 has a known open
finding for the next correction. This report does not create
`cdc-verification.md`.

## Planning evidence inventory and handback

- [Execution notes](artifacts/execution-notes.md): complete intake/readback,
  stable source identities, required manifest, conditional Clap source check,
  first failures, gate history and post-commit citation result.
- This closing report: candidate identity, scope, nine-row attestation and
  ownership handoff.
- Tracked Lykn specimens: the three `crates/lykn-cli/tests/fixtures/plugins/`
  paths in the source candidate. Generated JS and temporary project data were
  cleaned by the fixture on successful runs; no generated artifact is being
  offered as committed evidence.

I return mutation ownership of the assigned source and planning paths to CDC
for independent review. Slice01 is proposed-done only. CDC may inspect the
candidate and issue a preserved numbered correction within the five-pass limit.
I will not advance Slice02 or otherwise modify source/planning until CDC's next
assignment.

## Correction iteration01 return — 2026-12-08

This addendum preserves the initial candidate report above. The corrected
candidate is `3d3a9febf46183f832befccb15eb12db610a0407` on
`codex/cli-plugins-local`; its four changed source paths and iteration-specific
evidence are listed in [execution notes](artifacts/execution-notes.md). The
source worktree is clean. The scoped planning return is being committed
separately on `planning`; its hash is given in the handback message. No S02
implementation or acceptance was performed.

F01 resets both Clap external-capture inputs and checks the built command
state. `lykn test:unit` now exits 2 with Clap's `test` suggestion; ordinary
`build --help` succeeds; escaped `-- build --help` is left to core-only Clap
and does not spawn. A `compile` collision cannot retry invalid core arguments.
F02 preserves valid command claims through entry rejection, emits indexed
diagnostics in source order, disables all duplicates and keeps valid unrelated
providers. The selected malformed `broken-entry` exits 2 with its validation
diagnostic. F03 observes actual child cwd, proves the broken Lykn source is in
a declared workspace member using core `build`, and checks no-project help/list
from an ancestor chain with no `project.json`. F04 gates Unix-only test code
with `cfg(unix)`.

Final focused results: `cargo test --locked --offline -p lykn-cli --bin lykn`
203 passed; `--test plugins_executable` 4 passed; `--test run_permissions`
16 passed; all zero failures/ignored/filtered. The corrected canonical
`make check` passed dependency/citation checks, release build, Clippy, format,
Lykn syntax/source lint (188 files), Rust workspace, JS/Lykn suite and docs
(482 passed, 0 failed). The first full-gate attempt found three Clippy
`collapsible_if` warnings; all were fixed without suppression and the full
gate reran successfully. `make check-cited-paths` after commit passed with 64
documents / 601 historical citations. No Windows run is claimed.

| Row | Correction 1 CC disposition |
|---|---|
| S01-01 | **Attested; open.** Bounded schema table includes absent config/namespace, container/array, version/kind, malformed entry/name/summary/program/args, and unknown fields. Ordered duplicate/invalid-claim table confirms valid unrelated retention. |
| S01-02 | **Attested; open.** Built core-only parser state and real suggestion/status are asserted; ordinary help, escaped core name, invalid compile and `compile` collision controls pass without spawn. CDC must independently reproduce. |
| S01-03 | **Attested; open.** Indexed diagnostic order, selected invalid entry isolation, positive sentinel, static help/list and valid unrelated provider controls pass. |
| S01-04 | **Attested; open.** Real child reports exact `Deno.cwd()` root plus distinct nested invocation cwd and unchanged five-field context. |
| S01-05 | **Attested; open.** Existing exit-17/missing executable/context checks pass; selected malformed claim reports indexed validation diagnostic with exit 2 before spawn. |
| S01-06 | **Attested; open.** Invalid source belongs to a declared workspace package, and core `build` fails on its path while precompiled executable provider/help/list remain available. Generated output stays in fixture-owned `target/`. |
| S01-07 | **Attested; open.** Initial public guidance remains within the delivered contract; docs pass inside the canonical gate. No documentation change was needed for the correction. |
| S01-08 | **Attested; open.** Focused suites, corrected full gate, formatting/diff checks, and committed-HEAD citation gate passed. Prior Clippy and focused-test assertion failures are preserved in notes. Windows remains unrun. |
| S01-09 | **Attested; open.** Initial and correction prompts, CDC's failed-candidate review, iteration intake, candidate identity, four-path diff, validations and nine-row walk remain reviewable; exact planning commit is in the handback. |

Every ledger row remains `open` pending CDC's independent reproduction and
decision. No `cdc-verification.md` edit or self-acceptance was made. Mutation
ownership of the assigned S01 source and planning return paths is explicitly
returned to CDC. The S02 draft remains unissued and untouched.

## CDC final closure — 2026-12-08

CDC independently accepted all nine rows at source3d3a9feb after one correction.
See [CDC verification](cdc-verification.md) for the exact candidate, independent
203/4/16 focused tests, full make check (JS/Lykn1578 with67 steps; docs482),
committed citations64/601 and actual diagnostic/documentation controls.
The [CDC retrospective](cdc-retrospective.md) is complete. Initial doer
attestations and failed-candidate review remain historical evidence above.

Bubble-up: the executable increment assigned by Arc01 is delivered on the
dedicated task branch, unmerged/unpushed. No structural arc change is needed;
the reviewed fixes enforce the original contract. Source-provider preparation
and supported foreground lifecycle remain explicitly owned by S02/S03, with no
silent drop or claim of package/scaffold/book/platform completion. Update arc
status and issue the prepared S02 after its exact preflight amendment.
