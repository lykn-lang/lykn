# S01 — native lint: CC closing report

## Assignment and delivered revision

This report closes CC's initial assignment in `cc-prompt.md` against the eight
rows opened in `ledger.md`. CDC's independent verification, disposition of the
rows, retrospective, and slice acceptance remain pending.

- Source branch: `codex/cli-developer-commands`.
- Source commit: `fbef1d7bf9c466975213b1950680565112849762`.
- Tree: `b4a247d1417578bb9d9c3ff3a20e23d93cabc455`.
- Final task checkout status: clean.
- Source commit paths: exactly `crates/lykn-cli/src/main.rs`,
  `crates/lykn-cli/src/command_host/mod.rs`,
  `crates/lykn-cli/src/command_host/native/mod.rs`,
  `crates/lykn-cli/src/command_host/native/lint.rs`,
  `crates/lykn-cli/tests/native_lint.rs`, `README.md`, and
  `docs/guides/15-lykn-cli.md`.
- Planning close artifact: this report is uncommitted in the planning
  worktree; CDC owns the planning commit and any ledger disposition.
- CDC reports independent check observations `PASS 21/21, native0`; the
  canonical `cdc-verification.md` record and formal verdict are still pending.

The source changes add native lint Args/parser/handler registration, return
0/1/2 outcomes through the shared catalogue, and remove the central legacy
Lint variant, dispatch arm, and callback. The handler keeps format validation
as a `String` after no-path validation, resolves I/O against invocation cwd,
and tracks original display paths separately for sorting, diagnostics, and
JSON. The lint engine/rules and existing corpus fixtures are unchanged. The
README and CLI guide describe native source lint without project/Deno setup; the
guide now lists all 17 live rules, including `no-method-on-expression`.

## Validation and candidate applicability

After source and test edits were complete, the final focused candidate checks
passed:

- `cargo test -p lykn-cli --lib --test native_lint --test p11_lint_corpus --test plugins_executable --test native_fmt`: lib109, native-fmt4,
  native-lint7, p11 corpus2, executable plugins4; 126 passed, zero failed or
  ignored.
- `cargo test -p lykn-cli --bin lykn registered_lint_handler_returns_all_outcomes_from_invocation_cwd`:
  1 passed, 266 filtered, zero failed.
- The one final dirty-worktree `make check` exited 0. It passed dependency
  freshness; cited paths (64 documents, 601 historical citations accepted);
  optimized build; clippy; formatting; Lykn syntax; Lykn source lint (233
  files); all Rust test targets; the full source/Lykn test run (1732 passed in
  80 steps, zero failed); and documentation tests (485 passed, zero failed).
  Its final output was `All checks passed (build + lint + test)`.
- After committing those unchanged seven source paths, `cargo package --list
  -p lykn-cli` exited 0 without a dirty override. Its output includes
  `src/command_host/native/lint.rs` and `tests/native_lint.rs`.

The full gate ran on the dirty worktree immediately before commit. The root
receipt authorized the exact seven paths and confirmed clean diff checking;
`git commit --only` committed those same bytes without source edits between the
gate and commit. The post-commit package listing establishes module inclusion.
No post-commit full rerun was made solely to relabel the unchanged gate. The
candidate is local to the task branch; it is not integrated, published, or
accepted at arc scale. Linux/final arc platform evidence remains outside this
slice.

## Proposed ledger row walk

The statuses below are CC proposals only. Evidence strength is `attested` at
slice scale; CDC must reproduce affected claims before any row can be accepted.

| ID | CC proposed status | Evidence and limits |
|---|---|---|
|A08-S01-01|done|`native_lint.rs` registers Args/parser/handler and calls the real registration through `CommandCatalogue::execute`; handler-local test returned 0/1/2, with cwd distinct from process cwd. Inventory assertion expects `{fmt,lint}`, legacy9, core3, help1, total15. Final binary unit passed1. Independent wiring review remains due.|
|A08-S01-02|done|Literal clean/finding text, JSON shape, stream, and status controls passed; unchanged p11 corpus passed2/2, and full engine tests passed in make check. The p11 corpus itself still covers its existing 16 names; the additional method rule remains covered by existing engine tests and is listed in docs. No rule or fixture changed.|
|A08-S01-03|done|Native public tests cover no-path-before-format, bad-format-before-path, missing path, wrong extension, malformed input, Unix unreadable input, silent `.lyk`, recursion, sorted display paths, duplicate operands, and empty-directory success. Final native-lint integration population passed7/7. OS error wording is asserted by stable prefix only.|
|A08-S01-04|done|Handler test uses explicit cwd distinct from process cwd. Copied executable tests use relative Unicode/space paths and a directory from a project-free cwd with empty PATH; they passed. Display spelling and order are checked through JSON. Original String argv acceptance remains, including its existing non-UTF8 rejection; no expanded non-UTF8 operand claim is made.|
|A08-S01-05|done|Complete inventory assertion and lint help/invalid-flag/project-collision controls passed. Existing native-fmt and executable-plugin controls passed4/4; existing static root-help alphabetical and opaque-tail controls ran within `plugins_executable` and passed. CDC should independently inspect these controls.|
|A08-S01-06|done|README and ID-04c now identify the shared native host and no project/Deno requirement for source lint; the 17-rule list includes `no-method-on-expression`. Post-commit Cargo package listing includes both new Rust files. No book file changed.|
|A08-S01-07|done|Final focused and canonical gate counts/results are above; complete command streams are durable under `artifacts/`. The original native tool exec/poll result objects also remain in the conversation receipts. The raw logs are complete tee captures; some displayed tool outputs were truncated by the UI. The first sandboxed Cargo attempt failed before tests because the existing target lock was inaccessible; the first elevated compile found private-module path errors; a later fixture assertion initially expected the wrong duplicate-finding status. Each failure is preserved and the final gate passed. An initial format check reported rustfmt differences; rustfmt applied them and the final canonical format phase passed. This row is proposed, not yet independently reproduced.|
|A08-S01-08|done (proposed)|CC supplied this closing report and row walk. CDC reports 21/21 independent checks with native0, but the canonical `cdc-verification.md`, formal disposition, and retrospective are still pending. This proposal does not self-accept the row; CDC owns the final verdict and closure.|

Correction count remains **0/5**. Intake/build/test fixes and a corrected assertion
were within the initial pass; CDC did not issue a numbered correction prompt.

## Artifact inventory

CC-produced durable slice artifacts under `artifacts/`:

- `execution.md` — intake identity/extents/query coverage, validation history,
  counts, commit/package receipt, row evidence, and capture limitations.
- `focused-tests-initial.raw.log` — initial sandbox-denied Cargo lock attempt.
- `focused-tests-escalated.raw.log` — first elevated compiler failure.
- `focused-tests-after-path-fix.raw.log` — fixture-expectation failure after
  compilation; complete output preserved.
- `focused-tests-after-duplicate-fix.raw.log` — full focused set passed before
  the final added controls.
- `native-lint-handler-unit.raw.log` — handler-local unit passed.
- `focused-tests-final.raw.log` — final focused set passed.
- `native-lint-handler-unit-final.raw.log` — final handler-local unit passed.
- `make-check-final.raw.log` — complete final canonical gate output.
- `package-list-postcommit.raw.log` — committed package contents.

The failed `cargo fmt --all -- --check` output is retained in its original tool
receipt, not in a separate file. `artifacts/cdc-host.raw.log` and
`artifacts/cdc-host-exec.json` were created by CDC and are not CC-produced
artifacts. First-class plans, ledgers, prompts, and this close report are not
counted as supporting artifacts.

## Correction01 — held fixture repairs

CDC's fixed-ref review held S01 on three defects in `native_lint.rs` fixtures;
production review remained PASS and no S02 was dispatched. Under
`cc-prompt-iteration01.md`, the only source file changed was
`crates/lykn-cli/tests/native_lint.rs`:

- Unix copied-binary fixture uses separate-process `cp`, null stdin and
  asserted captured completion/status, following the existing native-fmt
  fixture. Non-Unix continues using `fs::copy`; existing executable-mode and
  empty-PATH assertions remain.
- Replaced Unix-only chmod000 with an all-platform invalid-UTF8 file test,
  retaining exit2, empty stdout, and the stable read-error prefix.
- Both spawned-child builders set `NO_COLOR=1` and remove `FORCE_COLOR`.

Correction validation passed: `FORCE_COLOR=1 cargo test -p lykn-cli --test
native_lint` selected7/passed7/failed0/ignored0; `cargo fmt --all -- --check`
exit0; `cargo clippy --all-features --workspace --all-targets -- -D warnings`
exit0. Raw direct streams are in `correction01-native-lint-force-color.raw.log`,
`correction01-format.raw.log`, and `correction01-clippy.raw.log`. The original
native command completion objects remain in conversation receipts; the test
completed poll reported session63577, exit0, 7/0/0 and
original_token_count195. The correction source change is not yet committed;
root's fresh GH/local-release/overlap receipt is pending. No duplicate full
make check was run; the earlier full gate remains scoped to the unchanged
fbef1d7 source candidate, and Arc08's corrected final gate remains required.

Affected CC proposed rows after correction01:

| ID | Updated CC proposed evidence (not acceptance) |
|---|---|
|A08-S01-03|Native-lint7 now re-reproduced under inherited `FORCE_COLOR=1`; error-read branch uses invalid UTF-8 bytes on every platform. The prior path/format/extension/parse/duplicate/recursive controls remain unchanged.|
|A08-S01-04|Copied binary test now uses separate-process `cp` on Unix and retains `fs::copy` on non-Unix, eliminating inherited writable executable descriptor risk; relative Unicode/space, no-project, empty-PATH controls remain.|
|A08-S01-05|Both children now explicitly normalize color environment. Help/error/project-collision behavior remains covered by the same seven tests.|
|A08-S01-07|Affected focused test7/7, format check and workspace clippy all exit0. Earlier full `make check` is explicitly not a gate at corrected correction01 tree.|
|A08-S01-08|Correction01 is executed pass1/5; updated report and raw evidence are present. CDC's formal verification, retrospective, and row dispositions remain pending.|

Correction count is now **1/5**. The initial-source commit/hash above is
unchanged. Correction01 commit is `3c4c0922bb5d18845df26d9cfccd061ddf3f0fcf`,
tree `ffdbfbe71dfec3089b8d5ec0941dd9e6aa7d573d`; it contains only
`crates/lykn-cli/tests/native_lint.rs`, has required contiguous trailers, and
the task source checkout is clean. Independent reproduction and acceptance
remain CDC-owned.

## Bubble-up to Arc08

1. **Assigned capability:** S01 delivered the Arc08 plan's first increment: a
   real native lint provider using the Arc07 shared host, preserving source
   lint outputs and existing behavior on the committed task candidate. The
   focused, full local, and package-list checks above support that claim. The
   commit remains local to `codex/cli-developer-commands`; root owns later
   release transport and Arc08 owns final integration/composition.
2. **Plan learning:** source review found the guide's ID-04c list said 16 rules
   while the live registry has 17, including `no-method-on-expression`. This
   was a narrow in-scope guidance correction and did not require changing the
   Arc08 sequence or scope. No new dependency or engine work was found for S02.
3. **Silent-drop diff:** all seven authorized paths are present in the source
   commit; no rule engine, fixture, dependency, workflow, book, unrelated branch,
   or remote action changed. The two new Rust files are included in the
   committed package listing. All named status/output/path/error modes in S01's
   recipe have corresponding controls, except platform-specific final Linux
   proof which the plan assigns to the arc gate. CDC's 21/21 check observation
   is not yet a formal verdict. Arc08's next-slice plan remains CDC-owned.
