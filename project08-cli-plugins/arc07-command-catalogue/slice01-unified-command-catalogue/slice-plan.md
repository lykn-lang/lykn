# Arc07 S01 — unified command catalogue and static help

2026-12-14; CLOSED8/8 at9ff after [independent CDC PASS](cdc-verification.md),
[close](closing-report.md) and [retro](cdc-retrospective.md). [Arc contract](../arc-plan.md),
[acceptance ledger](ledger.md). Initial and correction01 assignments are complete;
their issued texts remain immutable. Used1/5 corrections; all source/output leases returned.

## Useful increment and boundaries

An ordinary user gets one alphabetic Commands list containing core, shipped
and valid project commands, plus sorted `plugin` children, without provider
execution/preparation. The same catalogue governs protected names/aliases and
project selection. Delivery is a reviewed, runnable dedicated-branch candidate;
whole-arc composition/Linux/release integration remain arc-owned gates.

Source is exact7a5db68775731931c081119860bc5557715a4cdc/tree3533955391cfd259c95e7c7e3f5613b960f708fa
on `codex/cli-command-catalogue` in the attached task checkout named by the arc.
Root refreshed GitHub to the same source. Preserve shared release/other streams,
book, old refs and planning prestates. No source edit before explicit handoff.

Scope: new private catalogue module; wire existing typed parser/discovery/help/
selection to it; expose read-only project metadata; existing Clap string
feature; focused tests and current source guide/README. Core roots are only
check/compile/run, host help is separate, all11 non-core roots explicitly remain
shipped legacy for S01. S02 will migrate fmt genuinely; do not claim native
fmt in this interim increment. No backend launch/preparation/schema/grant,
formatter/engine/ABI/runtime/dependency-version/book/workflow change.

## Settled architecture and recipe

Recommended private API in `src/command_host/mod.rs` (sketch, not compiled code):

```rust
enum CommandOrigin { Core, Shipped, Project, Host }
enum CommandBackend { Core, Legacy, Executable, LyknProject, Package, Help }
struct CommandEntry { /* owned canonical name, aliases, summary, typed origin/backend */ }
struct CommandCatalogue { /* private runtime Command, BTreeMap entries, protected BTreeSet */ }
impl CommandCatalogue {
    fn from_runtime(command: clap::Command) -> Self;
    fn include_project_metadata(&mut self, discovery: &plugins::Discovery);
    fn protected_names(&self) -> &BTreeSet<String>;
    fn entry(&self, name: &str) -> Option<&CommandEntry>;
    fn runtime_command(&self) -> clap::Command;
    fn builtins_only_command(&self) -> clap::Command;
    fn root_help(&self) -> String;
}
```

Visibility is `pub(crate)` only as callers need it; no public SDK. Native backend
registration is S02: do not create unused future variants/stubs. Build the
runtime Clap tree recursively, then recursively consume/mutate every node with
display_order0, including generated help. Reflect actual built-in metadata;
only core3/host-help classification is explicit policy. Names/aliases are not
a second hand-copied root list. Keep the protected set restricted to built-ins
even after project metadata is included, so repeated plugin add stays valid.

Expose a read-only iterator/view in `plugins.rs` of already admitted canonical
name/summary/provider backend. Do not expose or duplicate provider preparation,
parse a new grammar, or add filesystem/network work. Its existing private
provider variants remain the execution authority. Catalogue stores metadata/
selection keys, not a self-reference into owned Discovery or a copied launcher.

In main: build catalogue→discover with its protected set→include valid project
metadata→handle exact three root help forms→parse the ORIGINAL prepared runtime
Clap Command and `Cli::from_arg_matches`→dispatch. Runtime never contains fake
project subcommands. Root help alone clones that tree, adds owned project
name/summary commands and renders Clap's standard usage/options plus one list.
Enable `clap`'s existing `string` feature in Cargo.toml for those owned strings;
no leak/unsafe/dependency/version/lock update. Pinned clap4.6.1 uses builder4.6.0;
local source confirms `Str: From<String>` is string-gated, build is recursive,
mut_subcommands accepts owned Command and display_order0 lexically ties names.

Replace the independent `core_command_names` inventory/fresh parse factories
with catalogue-derived protected/builtins-only trees. Existing dispatch remains
typed, explicitly legacy for those11 roots. External arm order stays: protected
name→strict builtins-only reparse; disabled project→attributed diagnostics2;
catalogue Project entry→existing Discovery provider; missing→strict normal
unknown/suggestion path; selected→unchanged existing launch. No fallback on bad
known flags. Preserve consumer cwd, original invocation cwd, opaque OsString
tail, status and permission handling. No global cwd/env mutation.

Help policy is binding: root --help/-h/help merged; typed known help paths work;
help PROJECT usage2/no execution; PROJECT --help remains explicit provider code.
`-- build --help` and `-- fmt --help` remain usage2. `plugin list` remains its
existing project-registration listing, not an invented new native-debug UI.

## Tests, falsifiers and retained behavior

Reuse `plugins_executable.rs` Harness/sentinel/probe and existing native tests.
Extend its static catalogue test with valid names opposing built-in declaration
order (e.g. aardvark-tool/zebra-tool). Independently expected public root list
is the14 declared names + hosthelp + those actual valid project names, sorted
lexically in ONE Commands section. --help/-h/help must agree. Old7a's fmt-first
and appended project block fail this oracle. Do not derive expected order by
calling the catalogue's own sorter.

Retain actual sentinel positive execution→marker, delete marker→all static
help/list queries leave it absent. Add help PROJECT rejection/no marker and
actual no-project/malformed namespace controls; do not weaken existing isolated
diagnostics. Nested plugin help via `plugin --help`, `help plugin`, `plugin help`
lists add/create/help/link/list/prepare/unlink exactly. Verify generated help's
middle position, not enum reorder alone. Preserve root header/options/version.

Adapt the current reserved-name unit test: real parser names+aliases+generated
help drive protection; inject a test-only Clap alias to prove it is reserved.
Typed origin/backend checks cover core3, shipped-legacy11, hosthelp and actual
three project backend categories. Extend collisions to shipped fmt and its
escape/invalid-known-flag case without removing original build/compile/help/
duplicate/suggestion controls. Reuse unchanged real_child tail/context/cwd/io/
status17 test (tail already contains --help/--allow-all/--/shell metacharacters).
No hook-only fake provider or parallel test farm.

Focused commands: locked/all-features binary unit tests for catalogue and
reserved/builtins-only behavior; full `plugins_executable` integration target.
Then ONE unchanged `make check` at committed substantive S01 candidate; derive
actual denominators, no copied Arc06 counts or duplicated docs gate. CDC
independently reviews complete changed call paths and reproduces affected
tests/real static help/escape controls; arc final Linux stays explicit. Include
source guide/README preservation and appropriate package inclusion check.

## Applied guidance and readiness

| Guidance actually loaded | Applied decision and proof |
|---|---|
|Rust CLI-05/10/14|Retain derive/typed parsing and standard help UX; dynamic metadata only in render clone. Real tail/known-error/ordered-help controls.|
|Rust TD-03/05/06, AP-02/25, EH-01|Reuse validated names; private owned catalogue/closed origin+backend types, borrowed observers; bad metadata remains diagnosed rather than panicking.|
|Testing discipline/validation gates, proportionate proof|Reuse actual Harness/positive sentinel and strict public expected order; focused targets then canonical full gate, no new verifier machinery.|
|Lykn philosophy Principles1–3, source-owned SKILL/guide15|User workflows remain lykn commands and source-only; no compiled-output workflow or book rewrite, contributor Cargo/Make kept distinct.|

Author inspected actual main parser/dispatch/help/fmt, Discovery/parse_entry,
config command-name validation, formatter engine and focused tests at7a5;
verified pinned Clap source APIs/string feature. Root approved two-slice spine,
help policy and clone/order mechanism. No unresolved S01 product decision.
Root read the complete five-file packet and approved recipe/read manifest/oracles.
Fresh root checks confirm task/local/GitHub source7a5 and nondivergent planning1c399.
Current acceptance/native gate evidence is in CDC verification; those initial
readiness observations are retained as pre-execution history.

## Ownership and records

Same user-approved contexts/models/authority as arc. CC writes only named source
paths plus delegated `artifacts/cc-execution.md` and its proposed
`closing-report.md`; CDC owns all canonical plans/ledgers/verification/retro.
Artifact home: this slice's `artifacts/`, for necessary direct raw gates/intake
and failures only; create on need. No readiness/export/archive packet. Full
native completion objects/exits are retained before formatting. No Python;
all authored helper/evidence/orchestration/JSON logic must be Lykn, actual
product Rust tests/direct native CLI are proper. Source commits require root's
fresh GH/local-release check, explicit path list/body file/adjacent trailers.

## Assignment history

| Assignment | Date/predecessor | Status |
|---|---|---|
|`arc07-command-catalogue/slice01-unified-command-catalogue/cc-prompt.md`|2026-12-14, initial|Issued after root full-packet PASS/fresh refs; coherent CC readback then explicit source lease; executed corrections0/5.|
|`arc07-command-catalogue/slice01-unified-command-catalogue/cc-prompt-iteration01.md`|2026-12-14,466|Completed9ff: one cfg(test) import, committed catalogue2/package0/fullmake0, independent9/native0. OriginalMAKE2/rawlimit/focusgap retained. Accepted8/8; correction1/5.|
