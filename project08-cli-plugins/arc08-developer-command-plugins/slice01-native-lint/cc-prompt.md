# CC implementation — Arc08 S01 native lint

Assignment: project08-cli-plugins / arc08-developer-command-plugins /
slice01-native-lint, initial pass. Root first-packet review PASS; this is the
current initial prompt, ISSUED on root's planning-commit handoff. Execute only
after root's explicit post-commit GO and source/build/test lease;
current assignment is recorded in `slice-plan.md`. Return to CDC
`/root/cdc_arc08`. User selected OpenAI gpt-6-luna/high CC, gpt-6.1-sol/high CDC
and final review; no model fallback. Whole Arc08 Autonomous Mode includes
Expedited Mode, within the finite arc, with independent acceptance. No shortcuts,
no skipped validation, no weaker evidence/review, no inferred source scope or
scope reduction/change, no timeline interpretation; Operator gates remain.

## Authority, language policy and source

Author only the seven source paths listed below in branch
`codex/cli-developer-commands`, attached checkout
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang`.
Current initial source d5dba507541ceca8a9615d9040c53ef8338bbe6b,
tree6ee599195ce1355c85f7a61de9d009eeab7f037a. Root refreshed GitHub, FF'd
clean local release621→d5, and clean-rebased taskaf→d5 (native0). Incoming
0aea6e2b18d2f854c825c603770d96a4823eca80,
62120687d14f979787f9561bfc7dddc22a8f4897 and d5 change14 paths in type
boundaries/emitter/JS classifier/helpers/match warnings/tests. Root inspected
the complete S01 source/guidance/host/lint/corpus/Make/workflow/lock delta af→d5:
zero; recipe unchanged. af817 remains accepted Arc07 dependency history;
its validation does not validate this new tree. Inspect branch/status first;
resolve actual drift/overlap with root, preserving incoming work. No edits in
canonical release or other streams. Root owns GitHub refresh/target receipts
before EACH source commit, rebase and final transport. No stationary-tip gate.
No remote actions, merge commits, force, publication, book writes, Arc09 or UAT.

All authored helper, script, orchestration, validator, evidence-processing,
JSON and command-construction logic MUST use Lykn. Do not author Python,
Ruby/Fennel/handwritten JS/Node or shell-as-logic. Direct native shell/CLI
invocations/simple filesystem lifecycle and actual product Rust/tests are
proper. NO Python execution is permitted; no temporary parity exception.
Generated outputs stay ignored target paths. No hidden bypass flag, weaker
assertion, skipped test, permission widening, retry/sleep/serialization fix.
Preserve every failure/raw-limit attempt and five executed corrective passes
per slice; initial work is not a corrective pass. Do not invent extra files.

## Required-reading manifest and intake

Read complete required text in bounded visible chunks; recover every tool
truncation before dependent edits. Record loaded extents/source identity and
missing parts separately from data-query coverage in this slice's
`artifacts/execution.md`. Brief contract readback must cite source/ledger and
explain routing/return, format validation timing, cwd/display separation,
0/1/2 and exact stream contracts plus exclusions. After coherent preflight,
proceed under this authority; no new human relay. Missing/conflicting binding
input blocks only dependent work and goes to CDC.

Required-full:

- This prompt, sibling `slice-plan.md` and `ledger.md`; parent `arc-plan.md`
  and arc `ledger.md`; source AGENTS.md and planning AGENTS.md.
- Installed `collaboration-framework` entrypoint; its required PM wayfinder
  and relevant intake/execution/ledger/iteration/closing rules. Resolve installed
  skills from current catalog; do not invent personal host paths.
- Installed `rust-guidelines` entrypoint and CLI argument parsing/error/testing
  chapters; `testing` entrypoint and testing-discipline/validation-gates guides.
- Source `crates/lykn-cli/src/command_host/mod.rs`,
  `crates/lykn-cli/src/command_host/native/mod.rs`,
  `crates/lykn-cli/src/command_host/native/fmt.rs`,
  `crates/lykn-cli/tests/p11_lint_corpus.rs`,
  `crates/lykn-cli/tests/native_fmt.rs`.

Required-section, bounded at baseline; re-identify symbols after drift:

- Project `project-plan.md`: Authorization/current Arc07 endpoint, Arc roadmap,
  Workflow/current endpoint and new Arc08 amendment. Project ledger: P08-18 and
  P08-A08. Earlier Arc06 narratives are reference-only.
- Source `main.rs`: imports/Cli/Commands through New; main and dispatch through
  native selection/core-only parsing; complete cmd_lint (baseline1379–1463).
- `crates/lykn-cli/src/lint/mod.rs`: module contract, lint_source, render_text,
  to_json and registry; `crates/lykn-cli/tests/plugins_executable.rs`:
  all four existing catalogue/static/opaque-tail integration controls.
- `skills/lykn/SKILL.md`: Before You Do Anything, selection/workflows and CLI
  guidance; `docs/philosophy.md`: three principles; `README.md`: Toolchain
  and local-command/help narrative; `docs/guides/15-lykn-cli.md`: formatter,
  static help/protected commands and entire ID-04c lint section.

Required-data (complete relevant population, not sample): rg for `Commands::Lint`,
`cmd_lint`, lint/native inventory assertions, and all call sites of lint engine
functions in `crates/lykn-cli`; inspect every matched migration caller/assertion.
Record command/results/query coverage separately from text reading. Conditional:
if writing Lykn helpers, load full source skill plus referenced surface,
anti-pattern and testing guides before authoring. No helper is required here.
Historical Arc07 records and unrelated rule bodies are reference-only unless a
changed dependency makes them binding; then load the exact material first.

## Implementation recipe

1. Add `crates/lykn-cli/src/command_host/native/lint.rs` following fmt's private
   registration shape: `#[derive(Debug, Args)] LintArgs { paths: Vec<String>,
   format: Option<String> }`, `#[arg(long)] format`, original field docs and
   command about text exactly `Lint lykn source (.lykn) for idiom/style issues`.
   `command() -> clap::Command`, `handle(&ArgMatches, &NativeInvocation) ->
   Result<CommandOutcome, clap::Error>` parses Args then returns execution.
   Keep public argument types/Clap semantics; no new flags, aliases/defaults.
2. Register lint alongside fmt in native/mod.rs; runtime augmentation,
   protection, dispatch and help already follow registration. Remove
   `Commands::Lint`, its central dispatch arm and `cmd_lint`; remove only
   newly unused imports. Do not retain a callback to the old central helper.
   In command_host/mod.rs update the existing complete inventory assertion to
   native `{fmt,lint}`, legacy9, core3, help1 (total15).
3. Move cmd_lint orchestration into private returning run, retaining the same
   lint engine APIs. No arguments prints original usage to stderr and returns2
   BEFORE checking format. Format None/text => text, json => JSON; invalid
   string prints original message and returns2 before path work. Keep format
   as Option<String>, not ValueEnum/Clap validation: the existing error order,
   diagnostic and status belong to the contract.
4. Separate operand/display paths from actual I/O paths. Resolve relative
   operands using NativeInvocation.cwd, without set_current_dir/env mutation;
   discovered relative descendants must retain the operand spelling in text
   diagnostics and JSON `file`, as the old command did. Use a private pair of
   display PathBuf and resolved PathBuf where needed. Preserve PathBuf native
   I/O; do not create external v1 context JSON. Preserve original String argv
   acceptance, including its existing non-UTF8 rejection, rather than inventing
   a broader operand protocol. Invocation cwd itself must remain native.
5. Preserve recursive `.lykn` discovery, silent `.lyk` exemption, existing
   unsupported-extension/missing/read/parse errors, sorted display file order
   using original operand spellings (including `./`, `..` and absolute versus
   relative paths; do not sort by normalized/resolved I/O paths),
   repeated operands/duplicates, empty-directory success, finding order and
   early-error behavior. Call unchanged `lint::lint_source` with original
   display path; no grammar/expansion/rule changes. Render exactly the old
   stdout data/stderr summaries. Return CommandOutcome 0 if no findings,1 if
   findings,2 for original usage/I/O/parse errors. Expected errors must regain
   control through catalogue.execute; process exit stays executable boundary.
6. Add focused Rust tests in new `crates/lykn-cli/tests/native_lint.rs` and
   handler-local unit tests. Keep existing p11 fixture/rule tests unchanged.
   Update README.md and docs/guides/15-lykn-cli.md narrowly to say native
   shipped lint uses the shared host and requires no Deno/project for source
   linting. Guide ID-04c currently says16 rules/omits no-method-on-expression;
   correct this narrow count/list alignment to actual17-rule registry without
   changing rules or historical p11 fixtures. Preserve examples and no-book scope. Avoid public API/dependency/
   workspace/engine/feature changes.

Guideline application: Rust CLI-05 Args derive preserves schema-built parsing;
CLI-16 preserves numeric status distinctions; CLI-55's SHOULD return rather
than deep exit supports typed host outcomes within the existing executable
boundary. CLI-34's SHOULD real-binary tests cover public exit/streams; use
existing std::process test conventions, no new assert_cmd dependency. Generic advice to
validate enum values in Clap is deliberately inapplicable to existing format
diagnostics/timing. Testing validation-gates' proportionate proof selects
existing corpus plus the focused architecture/public controls and mandatory
full repository gate; it does not commission a new harness/framework.

## Checks and explicit oracles

Architecture: a handler-local test obtains actual lint registration from the
catalogue, parses through its runtime tree and calls catalogue.execute. Use
real clean, finding and missing-path inputs yielding0/1/2 and assert afterward
so a hidden process exit or legacy callback fails. Set NativeInvocation.cwd to
temp different from test process cwd; assert resulting resolution/display.

Public compatibility, Rust actual binary/copy tests:

Concrete literal oracle: empty `clean.lykn` yields stdout empty, stderr
`✓ no lint findings (1 file(s))\n`, status0; JSON gives stdout `[]\n`, stderr
empty, status0. `sample.lykn` containing `(bind fs (require "fs"))\n` yields
status1, stderr `\n1 finding(s): 1 error(s), 0 warning(s)\n`, and stdout:

```text
sample.lykn:1:11: error [no-require]: `require` compiles to a CommonJS call that fails in the ESM output
  suggestion: use `(import "module" (names))` for ES-module imports
```

Include the final newline. JSON mode for that same input has empty stderr and
one literal expected finding: rule no-require, severity error, file sample.lykn,
that exact message/suggestion, span start line1/column11 and end line1/column18.
Expected JSON may be parsed against this literal object, never derived from
lint_source/to_json in the test. No-path and invalid-format messages are the
literal strings in original cmd_lint quoted in the recipe's source section.

- Small literal clean and seeded source fixtures assert exact completed status,
  stdout and stable stderr; literal expected JSON/schema/paths, not expectations
  computed by the same linter. Existing p11 clean/seeded test covers its16
  historical entries; actual registry has17 including no-method-on-expression.
  Retain existing engine method-rule unit/snapshot coverage; do not claim p11
  alone proves the complete current registry or change its assertions/fixtures.
- Text/default versus explicit text, json, no operand+bad format (usage wins),
  bad format+missing path (format wins), wrong extension, missing path,
  malformed source, read failure, `.lyk` only, recursive mixed directory,
  sorted multiple files and duplicate operands. Assert exact 0/1/2, no unwanted
  writes or accidental Deno invocation, and retained display path spelling.
  Use stable direct diagnostic fragments only where OS error wording varies.
- Copy current executable to temp, run from project-free Unicode/space cwd with
  empty PATH on relative files and directory; success proves no Deno/bootstrap
  requirement. Preserve the existing Unix raw-cwd capability without requiring
  unsupported filesystem names; reuse Arc07's platform-aware fixture pattern.
- Typed `lint --help`/`help lint`, invalid flag usage2, literal complete sorted
  root rows, protected lint collision and existing opaque external tails/static
  help controls. No new debug CLI to expose architecture.

Run direct focused native handler/public tests and unchanged p11 corpus plus
all four existing plugins_executable integration controls and native-fmt tests:
`cargo test -p lykn-cli --test native_lint --test p11_lint_corpus --test plugins_executable --test native_fmt`.
Run handler-local unit tests as well. `tests/protected_host.rs` tests compiler
protected-host writes, not these command-catalogue controls. Use `make help`, then canonical
`make check` once final changes are ready; no duplicate docs gate. Package-list
inspection establishes new module inclusion. Do not run broad optional suites
again absent changed inputs/failure. Actual Linux and final composition are
arc gates; missing those does not become an S01 claim.

Preserve WHOLE original native exec and every poll result BEFORE formatting
or extraction, using allowed execution artifact(s); preserve session IDs,
completed numeric exit, actual selected/passed/failed/ignored counts and full
direct raw logs. Continue polls to completion. Do not rerun just to obtain a
prettier transcript, reconstruct receipts or call absent output zero. Record
failed/raw-limit attempts honestly. `functions.exec` may transport direct calls
and persist original results; it must not become authored non-Lykn logic.

## Commit and return

Before commit, return exact changed-path intent to root for fresh remote/local
release receipt and actual overlap handling. Root owns commit mutation until
explicitly delegated. If delegated, use literal body-file and git commit --only
with exactly these paths (omit unchanged paths, do not add anything else):

```
crates/lykn-cli/src/main.rs
crates/lykn-cli/src/command_host/mod.rs
crates/lykn-cli/src/command_host/native/mod.rs
crates/lykn-cli/src/command_host/native/lint.rs
crates/lykn-cli/tests/native_lint.rs
README.md
docs/guides/15-lykn-cli.md
```

These seven exact source paths govern.
Include contiguous trailers `Co-authored-by: Codex <noreply@openai.com>` and
`Co-authored-by: Billo AI <ai-engineering@billo.systems>`.
No blanket staging, source commits containing planning, or remote action.

Return exact commit/tree/status and source/build/test lease. Write only owning
slice `artifacts/execution.md`/necessary raw logs and `closing-report.md` in
planning if explicitly leased by CDC; otherwise send evidence for CDC to save.
Closing report identifies this assignment, walks all8 ledger rows as proposed
dispositions with evidence strength/actual commands/results, inventories durable
artifacts, reports correction0/5 and all unresolved findings, and bubbles the
usable migration/limitations up to arc. Do not self-accept ledger rows. CDC
independently verifies, closes and writes retrospective, then opens S02 within
existing authorization. No new human permission loop for routine handoff.
