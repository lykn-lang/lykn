# CC — Arc07 S01 unified command catalogue

Initial assignment issued2026-12-14 after root's complete five-file packet
review PASS and fresh source/planning checks. Begin required intake/readback;
source mutation waits for CDC's explicit lease after coherent readback. Same existing
OpenAI GPT-6-Luna/high CC; CDC Sol6.1/high independently reviews this slice.
This is implementation, not investigation or authority to redesign the CLI.

## Outcome, input and authority

Deliver one real alphabetic/static root catalogue plus alphabetic shipped
namespace help, with one protected inventory and preserved external dispatch.
Use [slice plan](slice-plan.md), [eight-row ledger](ledger.md) and
[arc contract](../arc-plan.md). Duncan selected core check/compile/run and
native Rust shipped providers. S01 intentionally retains all11 shipped roots
as explicit LEGACY bindings; S02 genuinely migrates fmt. Do not claim complete
Arc07/nativefmt or begin another slice, book/Arc08/UAT work.

Task source is `codex/cli-command-catalogue`, existing attached
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang`,
clean7a5db68775731931c081119860bc5557715a4cdc/tree3533955391cfd259c95e7c7e3f5613b960f708fa.
Root refreshed GitHub to this same pin. Shared `.worktrees/0.6.x` and its
source/refs/outputs belong to another stream: leave them alone. Preserve old
Arc06 refs, unrelated planning and two S04 prestates. No new checkout/context.

Root has read and approved this complete first packet. CDC accepts your source-
cited readback and explicitly transfers named source/index/Git/build/test
leases. Root task writers freeze through author then CDC verification. Return
all leases promptly after actual commands, before long closing appends.
Before EACH source commit request root's fresh GH/local-release check through
CDC; root owns network/rebase/transport and resolves actual overlap. Do not
force/reset/rebase/push/trigger CI or assume Arc06 remote authority. There is
no stationary-tip requirement or extra human approval for routine local work.

## Required reading and intake

Required-full: this prompt, slice-plan.md, ledger.md, ../arc-plan.md; current
task AGENTS.md. Those are the complete current contract; old Arc06 prompts and
the historical proposal are reference-only, not another intake corpus.

Required-section, before edits, at source7a5:

- `crates/lykn-cli/src/main.rs`: Cli/RunArgs/Commands/PluginCommands and full
  main/dispatch/help/protected-parser helpers (lines1–638), plus existing two
  reserved/builtins-only tests near2330. Preserve remaining command helpers.
- `src/plugins.rs`: Provider/PluginCommand/Discovery/static discover/parse_entry
  (lines1–516); `src/config.rs` command-name predicate (208–214). These are
  relative to crates/lykn-cli. No launch/preparation edit is authorized.
- `crates/lykn-cli/tests/plugins_executable.rs`: full existing Harness and four
  behavioral tests; reuse them. Read relevant fixture bodies when extending
  sentinel/probe use, not unrelated compiler tests.
- `skills/lykn/SKILL.md`: Before You Do Anything and lykn CLI/project-local
  sections; `docs/philosophy.md` Principles1–3; guide15's ID-04f/04g help,
  ownership and external-tail paragraphs. Contributor tools remain distinct
  from normal user tooling. No new Lykn helper is needed.
- Installed rust-guidelines entry and actual CLI-05/10/14 sections in
  guides/14-cli-tools/02-argument-parsing.md; TD-03/05/06 in05-type-design.md;
  EH-01 in03-error-handling.md; AP-02/25 in11-anti-patterns.md. Testing entry
  and its testing-discipline/validation-gates guides. Reuse reliably loaded
  collaboration3.2/PM contracts; reload named sections if no longer available.

Verified dependency witness: Cargo.lock pins clap4.6.1/builder4.6.0. Author
read local builder command.rs build/mut_subcommands/display_order and generated
help construction, plus str.rs's string-gated From<String>. Recheck these exact
APIs if source/dependencies differ; do not substitute latest-doc guesses.

Read complete named extents, recover truncation and record concise coverage
and a source-cited contract readback in `artifacts/cc-execution.md`: explain
ownership/protection phases, render-only project nodes, help/escape behavior,
external opacity, interim fmt legacy and real falsifying tests. No new reading
report file. Resolve missing/conflicting binding input before dependent edits;
receipts alone are not understanding. No secret-marker intake check.

## Binding design and worked implementation

1. Add private `src/command_host/mod.rs` with the concrete catalogue API sketch
   in slice-plan's Settled architecture and recipe. Separate typed Origin
   (Core/Shipped/Project/Host) from Backend (Core/Legacy/Executable/LyknProject/
   Package/Help). Own metadata/Command and borrow observers; no public SDK,
   self-referential Discovery or speculative unused native variant.
   `from_runtime(Command)` builds recursively then recursively sets EVERY
   subcommand's display_order0, including generated help. Reflect actual names,
   all aliases and summaries, classify only core3/hosthelp specially, and
   derive the protected BTreeSet from built-in entries. No copied14-name list
   for runtime policy. All11 other roots are Shipped+Legacy in S01.
2. Expose a static read-only metadata iterator/view from existing Discovery in
   plugins.rs (name/summary/actual provider backend). Include only already
   admitted entries; preserve original disabled/duplicate diagnostics. Metadata
   conversion must not resolve/fetch/build/import/run providers. Reuse existing
   validated command spelling. Keep provider state/launch in existing adapters.
3. Main flow: catalogue from actual Cli::command→discover with protected set→
   include project metadata→exactroot help check→parse catalogue's ORIGINAL
   prepared runtime Command→Cli::from_arg_matches→existing typed dispatch.
   Replace fresh parser/reservation factories with catalogue-derived versions.
   External selection consults catalogue ownership, then obtains the existing
   Discovery provider. Preserve ordering: reserved strict reparse first,
   disabled attributed diagnostics2, valid project, then unknown strict fallback.
   Do not capture known-invalid flags as project invocations.
4. Root help alone clones prepared runtime, adds owned project name/summary
   nodes, sorts recursively and calls Clap rendering. Enable existing clap
   `string` feature (`derive` retained) in crates/lykn-cli/Cargo.toml. No new
   crate/version/lock change, Box::leak, unsafe static lifetime or full custom
   renderer/parser. Keep standard usage/options and one merged Commands list.
   Never use those fake project nodes for argument parsing. Remove obsolete
   append-only Discovery::catalogue_text if unused; no new allow/dead stubs.
5. Exactroot --help/-h/help must agree and remain static. Typed known help
   works, including help compile exposing real flags. `help PROJECT` stays
   usage2/no execution; PROJECT --help stays an explicit opaque invocation.
   Both `-- build --help` and `-- fmt --help` stay usage2. Plugin-list's current
   project-only contract remains; no new listing/debug option. Native/global
   cwd/env/context creation is not introduced.
6. Add focused behavior to existing Harness/unit homes per slice plan. Keep
   existing marker positive control, error/collision/duplicate/suggestion,
   exact-tail/context/cwd/io/status17 tests and provider contracts. Verify root
   names with an independently specified expected lexical list and nested
   add/create/help/link/list/prepare/unlink. Opposing project names make the
   old fmt-first/append-only binary fail. Preserve all useful old assertions.
   One test-only alias must demonstrate protection follows real Clap metadata.
7. Update current CLI guide and source README for actual merged/static help,
   explicit core/shipped protection and help-PROJECT boundary; preserve ordinary
   lykn workflows and flag semantics. No nativefmt completion/book alignment
   claim, broad docs cleanup or compiler/generated-output change.

Origin/backend and parser construction are binding; private naming/mechanics
may improve the recommended sketch while retaining its contract and evidence.
Explain a contract-preserving improvement on return. A material behavior/API/
failure/scope change stops affected work for CDC/root, not implementer choice.

## Paths, validation, commits and return

Source writes ONLY:
`crates/lykn-cli/Cargo.toml`, `crates/lykn-cli/src/main.rs`,
`crates/lykn-cli/src/command_host/mod.rs`, `crates/lykn-cli/src/plugins.rs`,
`crates/lykn-cli/tests/plugins_executable.rs`, `docs/guides/15-lykn-cli.md`,
`README.md`. No engine/formatter/config grammar/lock/workflow/book path. A
necessary unexpected path or consequential mismatch returns to CDC first.

Run locked/all-features focused catalogue/builtins binary units and full
`cargo test --locked --all-features -p lykn-cli --test plugins_executable -- --nocapture`.
Then ONE unchanged `make check` at the committed substantive candidate; normal
cleanup/rebuild only. Make already tests docs: no duplicate docs command.
Native package-list inclusion is appropriate for new module delivery. Derive
actual selected/full populations and missing checks from this pin; don't copy
old counts. Failure stops affected dependent work; retain original raw/exit,
no retry/skip/weaker assertion/thread cap or permission workaround.

Protected codehome mutations require_escalated UP FRONT. Commit only actual
named paths with native `git commit --only` and a full literal message FILE;
actual body must show adjacent Codex/Billo AI trailers. Root's fresh release/GH
check precedes each source commit; no silently staged parallel files. Preserve
all original completion objects/native exits before formatting/display, plus
directly needed raw output under this slice's artifacts/. No helper framework.

No Python execution. All authored helper/validator/evidence/orchestration/JSON
logic must be Lykn; actual product Rust tests and direct native CLI are proper.
No standalone shell/Node/Ruby scripting substitute or remote publication.

Return source/ref/tree/status, actual changed paths/message, gate argv/cwd/env/
native results/populations/raw paths and proposed disposition of ALL8 rows.
Delegate only `artifacts/cc-execution.md` and proposed `closing-report.md`
planning writes; CDC owns ledger/verification/retro. Return all source/index/
build/test leases before a long final append. Independent acceptance, final
Linux/arc composition and root integration/publication stay explicitly held.
