# S02 CC execution record

## Intake and contract readback — 2026-12-14

### Source identity

- Checkout: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang`
- Branch: `codex/cli-developer-commands`
- Initial HEAD: `3c4c0922bb5d18845df26d9cfccd061ddf3f0fcf`
- Initial tree: `ffdbfbe71dfec3089b8d5ec0941dd9e6aa7d573d`
- Initial status: clean.

### Bounded material loaded

- Current `cc-prompt.md`, `slice-plan.md`, `ledger.md`, parent Arc08 `arc-plan.md` and current ledger. The current slice plan and prompt agree on eight open rows, eight source paths, no unresolved product decision, and a readback-before-source-lease handoff. Arc08 constrains this delivery to S02; no book, Arc09, or human UAT work is authorized here.
- Current Project08 `AGENTS.md` and task-source `AGENTS.md`; reused previously loaded collaboration, Rust/CLI, Lykn, testing and recordkeeping guidance without reopening historical archives.
- `main.rs`: New Args/dispatch; complete New-owned section `check_project_name` through `find_local_testing_package`; related validator/template unit tests; all caller references and inventory query results.
- `config.rs`: overlay path/read/write/remove implementations and existing overlay tests; whole-crate query of all `write_overlay`/`remove_from_overlay` call sites.
- Complete baseline `tests/scaffold_runway.rs` (both tests, 159-line baseline); accepted `command_host/native/lint.rs` and `native/mod.rs`; `native_fmt.rs` fixture copy and child environment controls.
- README Quick Start and CLI guide ID-00; `plugins/scaffold.rs` `parse_name` boundary.
- Complete whole-crate query:
  `rg -n 'Commands::New|cmd_new|check_project_name|validate_project_name|project_json_template|deno_json_template|mod_lykn_template|find_local_testing_package|write_overlay\(|remove_from_overlay\(' crates/lykn-cli`
  Results showed the sole `Commands::New` dispatch in `main.rs`, New-owned validator/template/copy/search helpers and their existing unit tests there, New's overlay call plus two independent existing `write_overlay` callers and one `remove_from_overlay` caller, and the config overlay tests. `plugins/scaffold.rs` has a separate `CommandName::parse` path; no shared validator refactor is warranted. An initial broad documentation grep exceeded display limits; the required README and ID-00 extents were then read directly in full.

### Contract readback

S02 moves ordinary `lykn new` into a returning native handler and preserves its current generated project, diagnostics and bootstrap behavior. The handler receives invocation cwd explicitly; actual filesystem paths resolve against that cwd while diagnostics retain the original display spelling. Name validation, including accepted trailing hyphens, occurs before filesystem work and keeps current messages/status behavior. Destination refusal and first-error partial-write behavior remain; no rollback or cleanup is added. Template contents and write order, Rust `fs::copy` of the current executable, Unix mode 0755, optional local-testing overlay discovery/order/bytes, and silent best-effort Git initialization remain compatible. Missing Deno/Git/project context must not prevent cold project creation.

The existing overlay JSON renderer remains the single serializer. A narrow additive public Rust helper will accept distinct resolved I/O and display roots because native providers are binary-owned while config is library-owned; `write_overlay` delegates with identical roots to preserve existing callers. Document its errors and path meanings. This is a Rust service API addition, not a CLI/SDK/schema feature. The plugin-create name parser stays separate. README and ID-00 changes remain narrow.

Required tests retain existing New unit assertions, add literal seven-file template byte oracles and real registered-handler/process controls, including copied-binary cold bootstrap, cwd/display separation, overlay compatibility and error display, status/error behavior, Unix executable bytes/mode, and the existing scaffold runway. Test-only executable copying follows established separate-process `cp` on Unix / `fs::copy` elsewhere; children clear `FORCE_COLOR`, set `NO_COLOR=1`, and use null stdin. Product copy remains Rust `fs::copy`. No Python execution, authored Node/JS or shell-as-logic, hidden cwd mutation, bypass flags, skips, broadened grants, retry or serialization change.

Exact source allowlist is main.rs, command_host/mod.rs, command_host/native/mod.rs, new command_host/native/new.rs, new tests/native_new.rs, config.rs, README.md, and docs/guides/15-lykn-cli.md. At intake, the source/index/build/test/output lease was pending CDC's coherent-readback acceptance. Corrections were 0/5 and all eight ledger rows were open. No source edits or validation commands had run at that checkpoint.

### Author progress and tool-path qualification — 2026-12-14

CDC accepted the readback and transferred the exact eight-path source/index/Git/build/test/output lease. Implementation is underway in those paths: New is moving to the native catalogue; the config writer is receiving a distinct display-root path; cold-binary, literal-template, outcome, and cwd controls are being added; README/ID-00 are being aligned.

One initial source/config mutation used the patch API before the explicit protected-codehome native escalation requirement was noticed. The operation succeeded and made only in-scope changes; no rejection occurred and scope did not expand. CDC was notified. All subsequent protected source edits and planned build/test/output operations use require_escalated upfront. No validation result is claimed yet. Corrections remain 0/5; all eight rows remain open.

### Final source-edit boundary before canonical gate — 2026-12-14

Source edits are complete in exactly the eight approved paths: main.rs, command_host/mod.rs, command_host/native/mod.rs, new command_host/native/new.rs, new tests/native_new.rs, config.rs, README.md, and docs/guides/15-lykn-cli.md. No index changes or commit have occurred. The candidate moves New into the native catalogue, preserves the original line-continuation LICENSE constant and New name/template assertions, keeps the original success diagnostics, separates display and I/O roots for the overlay, and adds a config helper with old-wrapper byte coverage.

Focused validation on the current source:

- focused-tests-native-new-unit-final.raw.log: native New unit selection, native exit 0, 10 passed, 0 failed. Includes registered execution with explicit invocation cwd and exact local overlay bytes; executable-ancestor lookup takes precedence over a caller-cwd testing fixture.
- focused-tests-native-new-final.raw.log: native_new 3 passed and scaffold_runway 2 passed, native exit 0.
- focused-tests-overlay.raw.log: overlay library selection, native exit 0, 3 passed, 0 failed; wrapper bytes, ordering, removal and display-root write error.
- focused-tests-command-inventory.raw.log: command catalogue inventory, native exit 0, 1 passed, 0 failed.

Preserved failed attempts and corrections:

- focused-tests-native-new.raw.log: initial compile exited 101 on moved diagnostic args.
- focused-tests-native-new-after-compile-fix.raw.log: exited 101 after the broad argument replacement changed the fixture slice call too; raw contains E0277 and E0382.
- focused-tests-native-new-after-argument-fix.raw.log: native_new 2/3; the fixture caught a missing original publish --jsr --dry-run line. scaffold_runway did not run after that target failed.
- focused-tests-native-new-after-license-fix.raw.log: after restoring the baseline success line and LICENSE byte semantics, native_new 3/3 and scaffold_runway 2/2 passed.
- The first rustfmt invocation exited 1 and surfaced malformed test/license text. Its UI response was truncated and no standalone raw file was captured. A subsequent rustfmt parse response caught the commit-message string and one duplicate output statement; those native tool responses were not separately exported. The exact source defects were corrected, and the final cargo fmt --all exited 0. No earlier response is reconstructed or described as a full raw artifact.

The final canonical dirty-worktree make check is the single whole-project gate. It will run on the current unchanged old-base source bytes after the reported upstream drift; no source edit will follow it. Corrections remain 0/5 and all eight rows remain open pending close review.

### Canonical gate result — 2026-12-14

- Command: make check, run from the protected task checkout root.
- Native command session: 5958; completed poll exit: 0.
- Complete direct raw output: make-check-final.raw.log, 6,758 lines and 520,015 bytes. The gate ran against the unchanged S02 candidate based on 3c4c0922bb5d18845df26d9cfccd061ddf3f0fcf / ffdbfbe71dfec3089b8d5ec0941dd9e6aa7d573d. Root had reported upstream drift to 1f538e33443e1cbddd1355b0cfa7da295337d434 before the gate; this result is old-base S02 evidence, not integrated-tip evidence. No source edit followed.
- Gate result in the raw: Clippy passed; Rust targets report zero failures, including 110 lykn-cli library tests, 268 lykn CLI binary tests, and 1307 lykn-lang library tests; Lykn tests 1732 passed, 0 failed; documentation tests 485 passed, 0 failed; final make output says all checks passed.

CC candidate validation is complete on these bytes. S02 ledger rows remain open pending independent review and formal disposition. Correction budget remains 0/5. At the next checkpoint, the fresh root receipt and exact-path commit were still pending; no source had yet been committed.

### Post-commit handoff supplement — 2026-12-14

- Root supplied the fresh receipt and authorized exact-eight-path commit c8d2cb1a1341c5aa514e86c27225a6c5290d77ad / tree 9789674175a6d7d0edce049a1a76ea8c8b8f83ae. The working tree was clean on codex/cli-developer-commands before the package-list check.
- Normal cargo package -p lykn-cli --list, without dirty bypass, exited 0. Its complete raw is package-list-postcommit.raw.log (112 lines / 3,999 bytes); native/new.rs and tests/native_new.rs are present.
- All source/index/Git/build/test/output leases were returned to CDC/root after package-list. Root owns the clean rebase from the old-base candidate onto the current release tip and any current-tree integration checks. No ledger acceptance is recorded by CC; all eight rows remain open, correction budget 0/5.
