# CC S01 evidence

## Phase 1 intake, 2026-12-17

Open assignment cc-prompt.md, planning f03d254c7c76ef6f9033724496f92028bfb4d586.
Implementation context OpenAI gpt-6-luna high, as assigned. This is an intake
attestation for CDC review, with no source/Book edits or build/test execution.

### Text coverage

Read in manifest order using direct file reads. Ranges below are inclusive.
Source means /private/tmp/lykn-p12-a02-source at c1b83f6447b218b747432f16ab1e0fb44c5e91d0.
Book means /private/tmp/lykn-p12-a02-book at 8fa1a55dc674a17c0eeb6069ce3cb2b8faed0199.
Planning means the assigned .worktrees/planning tree at the issued revision.

1. Slice cc-prompt.md, slice-plan.md, ledger.md, artifacts/baseline-and-residual.md
   complete, including all proof/return commands and receiving witness.
2. Source and Book AGENTS.md complete, source skills/lykn/SKILL.md 1–911
   and docs/philosophy.md 1–465 complete. Initial combined output truncated
   the skill; subsequent reads 101–350, 351–600, 601–911 recovered it.
3. Arc02 arc-plan.md and ledger.md complete. Project plan Active Arc02
   authority 13–55, Outcome and authority 212–242, Mandate 262–282,
   Book delivery and verification 325–388. Project ledger complete,
   including P12-02/05/07/08/09. Assessment-and-design.md 28–90,
   158–242 covers evidence limits, dependency findings and design direction.
4. Intake README DX01/DX07; provenance.md complete; all three add logs
   and all repros/add config files including lock. DD-63 sections 2,
   3(a/b/f), 5–7. P08 slice01 plan and ledger complete, including AD-SP01;
   dependency-lifecycle arc plan and ledger complete.
5. Installed catalog entrypoints collaboration-framework 1–587,
   project-management, engineering-methods, work-verification,
   agent-coordination, testing, code-review, methodology-stewardship,
   rust-guidelines 1–611, javascript-deno-guidelines 1–767 complete.
   Project-management guides README, 01, 04, 05 complete; 02 canonical
   layout, existing records, slice documents, verification, retrospectives,
   compatibility and iteration filenames; 03 authority and implementation/
   iteration workflow. Recovered truncated 03 lines 175–201 separately.
   Engineering-methods 01 roles/shared invariants and Autonomous Mode
   (85–105, 330–555), 07 complete 1–532. Work-verification guides 01–05,
   testing 03 and methodology-stewardship 01 complete.
6. Rust 11 AP-02/AP-09, CLI configuration CLI-31 and testing
   CLI-34/37/38 with definitions. JS/Deno runtime basics ID-01–04,
   ID-07/17/23, testing ID-01–04/23/24, no-Node ID-05/06/07/16/23/24.
   The project's actual raw-config and native-addon requirements qualify
   generic Deno defaults; preserve native subprocess and existing test tools.
7. Source add.rs complete including tests. main.rs find_config_in/find_config,
   dev_config, cmd_add and callsites; config.rs 514–735. Read complete
   run_permissions.rs and source_context_path_routing.rs, relevant Makefile
   build/fresh/test/lint/check/citation/package targets, project.json,
   workspace and CLI Cargo metadata. Repository-wide rg for
   resolve_latest_version|cache_specifier|detect_kind found three definitions
   in add.rs and three calls in main.rs, no additional callers.
8. Book chapter30 4-lykn-cli.md complete (1–592) and
   5-project-structure.md complete (1–40), Makefile and book.toml complete.
   Source guide10 ID-02/03/13/15/16/22/26, related workspace and summary;
   guide15 ID-00/01, ID-04a, ordinary/plugin distinction in ID-04g,
   and quick reference. Additional passages must be loaded before editing.

No required item is presently missing. Output was bounded by ranges where
combined reads exceeded tool output limits. Query coverage above records
the complete helper-caller population, not a semantic reading of every
repository file. Future additional changed passages require their full
context first. Actual JSR-kind success is conditional on reachable registry
infrastructure; record the actual result. Browser/human visual acceptance
and cold-cache/platform generality remain outside these observations.

### State check

git branch --show-current, rev-parse HEAD, status --porcelain=v1
--untracked-files=all in each task tree returned source
codex/p12-a02-source c1b83f6447b218b747432f16ab1e0fb44c5e91d0 and
Book codex/p12-a02-book 8fa1a55dc674a17c0eeb6069ce3cb2b8faed0199,
both with empty porcelain output. No index/ref operations or source/Book
writes were performed. Planning write is confined to this evidence file.

### Contract readback

main.rs find_config_in walks to the nearest project.json for cmd_add,
which resolves latest before writing, upserts the exact import_pair, then
validates cache and finally calls detect_kind. Pass that same native path
to resolve_latest_version, cache_specifier and detect_kind in add.rs.
Each child needs --config after its subcommand and the owning directory
as cwd. Keep native OsStr/Path argument boundaries and fallible parent
handling. Fixing info alone leaves latest eval exposed to invalid ambient
configuration; using dev_config would import the local overlay into
registry preparation. config.rs effective_from_root and
write_effective_deno_config_from implement a dev-only merge and separate
generated config. Preserve raw project.local.json and unrelated parent/member
files. Deno owns default/custom/disabled lock handling and nodeModulesDir.
No extra grants, forced auto, lifecycle policy, or rollback. A latest
failure precedes the write; a fixed-pin cache failure retains the written
pair and warning, and kind fetch failure falls back to Runtime.

Real CLI controls must distinguish parent manual from owner auto and the
reverse, exercise exact no-symlink Turso 0.8.4 and repeated astring 1.9.0
with a real consumer, nested paths and Unicode, invalid ambient config for
latest, malformed/no-project/nonexistent package diagnostics and raw
overlay and lock locations. Use native child argument/cwd unit checks as
supplementary evidence, including kind fallback. A network error cannot
stand in for a missing package. P08 AD-SP01/D-2612-ACSP receives the
separate compact valid-JSON splice corruption demonstrated in the baseline;
no claim of universal add correctness or unsupported input.

Guide10 must distinguish root imports from member publishing metadata;
guide15 must teach ordinary add separately from plugin add. Both chapter30
lessons need a complete useful consumer and actual commands, including
failed-add and lock state; preserve the substantial plugin lesson. Run fresh
source artifacts, focused test, make check, committed citation gate, changed
Book fence selectors with actual counts, real Book examples, normal HTML/
EPUB and tool tests, inspect navigation and rendered passages. All ten
rows remain subject to CDC independent review and actual remote delivery
and planning readback. Commit only named source/Book files with both
trailers, yield clean trees and preserve separate cc01 outputs.

### CDC pre-edit intake checkpoint — 2026-12-17

Coordinating CDC independently read this complete intake/readback and compared
the reported coverage with the issued manifest, actual authority boundaries,
source callers/order/config helpers and mapped Book lessons. The readback
correctly distinguishes all three preparation routes, raw versus dev overlay,
no-version versus post-upsert failure, best-effort kind, Deno-delegated lock,
native path/cwd, the valid compact-JSON residual and actual paired delivery gates.
No missing consequential obligation or unresolved source/API decision was found.
Reading receipts remain CC attestation; this review does not claim they prove
comprehension or replace source/behavioral verification.

CDC independently queried actual HEAD/status in both task homes: source exact
c1b83f6447b218b747432f16ab1e0fb44c5e91d0 and Book exact
8fa1a55dc674a17c0eeb6069ce3cb2b8faed0199, both clean with no index changes.
CC explicitly stopped without dependent source/Book edit/build/test/commit.
This checkpoint is committed before internal phase2 release. CDC's baseline
outputs remain separate; CC implementation may use only new cc01 destinations.
Software/Book/delivery ledger rows remain open until actual independent proof.

## Phase 2 implementation and author checks — 2026-12-17

After CDC's committed pre-edit checkpoint and explicit internal release, I owned
the two task trees and their indexes. Source `add.rs` now threads the same
`project_json: &Path` through latest resolution, cache preparation and kind
lookup. Its shared native `Command` builder passes `--config` after the
subcommand and sets cwd to the config parent. The fallible parent boundary and
existing subprocess errors remain explicit. The three `cmd_add` calls use the
already found path. No dev overlay, permission, lock or nodeModulesDir policy
was introduced. Ordering and best-effort kind fallback are unchanged.

Added native argv/cwd and kind-failure unit controls plus seven real CLI tests
in `crates/lykn-cli/tests/dependency_add.rs`. These exercise fixed Turso under
conflicting parent settings, clean repeated astring and an actual consumer,
nested Unicode/space paths, invalid ambient configuration during latest
lookup, the reverse manual-mode refusal, malformed/no-project/real nonexistent
package diagnostics, and raw overlay and default/custom/disabled lock state.
Latest actually resolved `npm:astring@1.9.0` at this cutoff. Cache failure keeps
the written pair. Guides 10/15 and both chapter30 lessons teach the owner,
member metadata, exact pair, configured Deno state and partial failure. The
new complete astring consumer printed `42`. Plugin teaching was retained.

Source author output is under `/private/tmp/lykn-p12-a02-source/target/p12-a02/s01/cc01/`.
Commands used the task binary, Deno2.9.6 and Cargo/system PATH, standard
`DENO_DIR=/Users/oubiwann/Library/Caches/deno` and the retained warm
`LYKN_TURSO_DENO_DIR=/Users/oubiwann/lab/lykn/mycelium/workbench/turso-smoke-cache`.
The warm Turso cache and macOS ARM64 do not establish cold-cache portability.

| Actual command | Result |
| --- | --- |
| `make fresh-artifacts` | Exit0, `fresh.log`, release binary and five workspace packages built |
| `cargo test -p lykn-cli --test dependency_add -- --nocapture` | `focused.log` 5/7 with sandbox DNS denial. Authorized network rerun `focused-network.log` 6/7 exposed the actual missing-package diagnostic. Corrected the assertion to require that genuine diagnostic; `focused-network-02.log` exit0,7/7. Network failure was never counted as the negative oracle. |
| `make check` | `check.log` failed on the existing stale-compiler guard after the test source changed. Refreshed the Rust source input mtime with `touch crates/lykn-cli/src/add.rs` and reran the real compiler build. `check-02.log` records `Compiling lykn-cli` and exit0. After a guide10 prose/comment correction, `check-03.log` exit0, all Rust suites including7 add tests, 1763 corpus tests/94 steps and486 docs. No guard was bypassed. |
| `make test-publishing` | `publishing-tests.log` exit0, dist unit/snapshot and CLI integration tests passed without accepting snapshots. |
| `lykn add jsr:@lykn/testing@0.5.2` in isolated project | `jsr-kind.log` exit0 with actual MacroModule note; `jsr-probe/` retains the config and lock. |
| `make check-cited-paths` after source commit | `cited.log` exit0,64 documents and601 historical census citations. |

Author source `af8057260c8dbb2b0f25f8afe4a9661509b7d791` on
`codex/p12-a02-source` changed only `crates/lykn-cli/src/add.rs`,
`crates/lykn-cli/src/main.rs`, `crates/lykn-cli/tests/dependency_add.rs`, and
`docs/guides/{10-project-structure,15-lykn-cli}.md`. Both required contiguous
coauthor trailers were included. Source was clean when yielded to CDC.

### Book author proof and preservation chronology

Book output is under `/private/tmp/lykn-p12-a02-book/target/p12-a02/s01/cc01/`.
The first fence invocation used the wrong working directory and exited127 in
`fences.log`. Corrected `fences-02.log` and `fences-03.log` exited0 with5/5
selected Lisp blocks and0 skipped. The project-structure lesson has0 Lisp
blocks. The docs route ignored the requested `--out-dir` for generated doctest
files and used the config-parent `target/lykn/test/doctest/` location. The
final CDC proof explicitly copied that generated population into its new
retained evidence directory. `tools.log` records `make test-build` exit0,
formatting/clippy and15/15 tool tests.

`example-new.log`, `book-example/example-add.log`, `example-repeat.log`,
`example-run.log`, and `example-failure.log` retain the actual fresh project,
nested add, repeat, consumer42 and genuine nonexistent-package exit1 with its
written pair. After removing both failed aliases, the member workflow succeeded
again in `book-example/example-member-add.log` and `example-member-run.log`.
The wrapper's final `cat` used the wrong log path, while the add and consumer
themselves succeeded. The example retains its generated project, lock and output.

The first normal render used `PUBLISH_CONTENT=target/p12-a02/s01/cc01/book`
and `render.log`. After inspecting EPUB, I removed a prose Markdown link that
the EPUB renderer left with a `.md` destination. I moved the entire first
render to `book-initial` and repeated the same literal `book` destination with
`render-02.log`. This violated the binding unique literal renderer destination
rule. Both complete historical HTML/EPUB outputs and both logs survive, but
the first two commands were noncompliant. CDC checked the new `book-03` and
`render-03.log` absent before releasing the corrected exact command. That
render passed with HTML/EPUB, with the existing mermaid0.5.0/host0.5.4 warning.
The two final HTML lessons and extracted EPUB lessons matched the inspected
final-prose bytes by `cmp`; previous/next destinations and EPUB nav/toc entries
were checked. `cli.epub.html` and `structure.epub.html` retain extracted
inspection copies. No browser, ereader or human visual acceptance was performed.

Author Book `e7d0d4e96920dd716c784f7ba34e91473154d06b` on
`codex/p12-a02-book` changed only the two chapter30 lessons, with both required
coauthor trailers. Both trees and indexes were clean on yield. I performed no
fetch, rebase, push or publication. The independent CDC verification and
delivery records own those later observations.

### Independent delivery handoff

CDC retained the original author commit under each repository's
`codex/p12-a02-recovery-s01-author`, rebased source cleanly to
`c0b5acde06d0bdd0a6bfb96aa1e382e60e7960ae` on release base
`2f15f7cb3345cebacde99f05312463bc775d14de`; range-diff was unchanged.
CDC's independently reproduced gates, real latest404 unchanged-manifest and
JSR macro control, normal fresh render, and remote receipts are recorded in
root `cdc-verification.md` and source/Book `cdc-rebased01/` outputs. The first
source CI attempt failed an unchanged kernel-only shared-output test; the raw
job log is retained, three local parallel replays did not reproduce it, and
the unchanged failed job's second attempt succeeded. Five sibling jobs passed
on the first attempt, and all7 add controls inside the failed publishing job
also passed. Book build/deploy/rolling
publication succeeded. Planning push/readback and the CDC retrospective remain
separately owned gates. No independent acceptance is inferred from this author
attestation.
