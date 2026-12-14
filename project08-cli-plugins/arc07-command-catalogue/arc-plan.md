---
arc: arc07-command-catalogue
project: project08-cli-plugins
status: closed
version: "1.0"
implementation-source: release/0.6.x
---

# Arc07 — command catalogue and a native shipped formatter

2026-12-14. Parent: [project plan](../project-plan.md); [composition ledger](ledger.md).
The [research proposal](../artifacts/research/cli-core-and-shipped-plugins.md)
remains historical design evidence. Duncan now explicitly selected `check`,
`compile`, `run` as core and native Rust providers for shipped plugins, and
authorized this whole finite arc in Autonomous Mode with the same models.
This resolves those proposal choices; it does not implement or authorize
Arcs08–12, project-owned mdify setup, book rewriting or renewed Arc06 UAT.

Final2026-12-14: CLOSED9/9, children16/16 ataf817e59f5b04f3d7eb35d8da866ac5ff46b3009/
tree84a01a9881e323b6284004a676557cbb6a612e9c. S01/S02 eachclose8/8/use1of5.
Actual Macfullmake0/CDC12native0, normal Ubuntu6/6/native_fmt5physicalcase,
sole unconditional composition and usable canonical source/bin delivery PASS;
[CDC verification](cdc-verification.md), [close](closing-report.md), [retro](cdc-retrospective.md).
Task/canonical/GitHub release are exactaf817; core3/nativefmt1/legacy10/hosthelp.
P08-16/P08-17/P08-A07 done, project11done22open33. Stop07; later arcs/book/UAT held.

## Accepted outcome and inventory

One authoritative catalogue supplies command ownership, protected names,
selection and static help. Actual merged root command rows are alphabetical:
`add build check compile dist fmt help link lint new plugin publish run test unlink`,
with valid project names interleaved lexically. Generated host `help` is included.
`plugin` children are `add create help link list prepare unlink`, including
generated help. Existing command flags, aliases and deprecated build flags stay.

| Origin | Arc07 endpoint | Later owner |
|---|---|---|
|Core|`check`, `compile`, `run`, tightly bound to compiler/execution|Retained core|
|Host facility|help/version/selection; not an implementation plugin|Command host|
|Shipped, native Rust|`fmt`, genuinely registered/parser+handler through shared host|This arc|
|Shipped, explicit temporary legacy adapters|`lint`, `new`, `test`|Arc08|
|Shipped, explicit temporary legacy adapters|`add`, `build`, `dist`, `link`, `publish`, `unlink`|Arc09|
|Shipped, explicit temporary legacy adapter|`plugin` and its six existing operations|Arc10|
|Project|Existing executable, local Lykn and exact JSR registrations|Preserved; own-project setup remains Arc11|

Origin and backend are distinct typed properties. An external Rust executable
remains an executable provider; shipped native Rust does not imply a dynamic
ABI. No runtime/dependency/crate-per-command/SDK/plugin-grammar expansion.

## Finite delivery and dependencies

| Slice | Usable result | Dependencies and delivery |
|---|---|---|
|[S01 unified catalogue](slice01-unified-command-catalogue/slice-plan.md)|CLOSED8/8 locally at9ff: merged/static root help, sorted nested help and protected ownership; external tails preserved|Actual fullmake0/independent9/native0. All11 non-core roots, including fmt, explicitly remain legacy in this interim increment.|
|[S02 native fmt provider](slice02-native-fmt/slice-plan.md)|CLOSED8/8 ataf817: real registered formatter/typed host return/cold behavior and source guidance|Current fullmake0/independent12native0, actualUbuntu6/6/native_fmt5 physicalcase, final close/retro. Only fmt leaves legacy, other10 stay assigned above.|

Both increments include affected tests, source docs and canonical full `make
check`; no separate validation slice. S01 can close on actual local proof and
independent review while the arc owns remaining final Linux/composition/delivery
gates. Formal arc close independently composes both increments at one final pin;
accepted child links alone are insufficient. A task candidate is usable through
its checkout binary but is not an integrated or published release.

## Implementation spine

Keep Clap typed command parsers. S01 adds private `src/command_host/mod.rs`
with `CommandCatalogue`, `CommandEntry`, `CommandOrigin` and `CommandBackend`.
The recursively built runtime Clap tree is the source for built-in names,
aliases, summaries and generated help. Classify only the selected three core
names specially; remaining real roots are shipped legacy, and generated help
is host-owned. Derive protected names from those entries, before project
discovery, and never include project names in that protected set.

Admit metadata views from existing static Discovery into the same catalogue;
retain provider state/preparation in the existing adapters. Selection consults
catalogue ownership before obtaining the existing project provider. Retain
disabled-entry diagnostics before unknown-command fallback. Do not duplicate
the complete command inventory in an independent reservation list.

Build the complete Clap tree before recursively applying `display_order(0)`
to EVERY subcommand, including generated help. The runtime tree stays typed.
A separate help-only clone adds admitted project names/summaries, owned via
the existing Clap `string` feature, and renders the standard help header/
usage/options plus one merged Commands section. Never parse provider tails
against those help-only nodes. No string leaks or custom full parser.

Binding help policy: exact root `--help`, `-h`, and `help` render merged static
help. Known command help, including `help fmt`, stays typed Clap help.
`help PROJECT` remains unsupported usage2 and runs no provider. Explicit
`lykn PROJECT --help` remains opaque provider invocation and may execute code.
`lykn -- build --help` and `lykn -- fmt --help` remain usage2; invalid known
flags cannot fall back to a project registration.

S02 pairs fmt's typed parser factory and native handler in a private shipped
registration, constructs its runtime command through the catalogue, and routes
native/project selections through the shared host. Remove `Commands::Fmt` and
`cmd_fmt`; merely relabelling the old central branch fails acceptance. The
native handler returns a typed outcome/error to the executable boundary, which
owns process exit; engines remain `lykn_cli::reader`/`formatter`. Preserve
caller-relative paths and stdout/stderr/exit/write/check behavior, including
check taking precedence if both flags are present and no-files status1.
Do not change global cwd/env. Existing external adapters retain consumer-root
cwd plus invocation cwd/context, native argv, grants, numeric exit and signal
boundaries. No workspace/Deno/preparation requirement is added to fmt.

Native context retains PathBuf/OsString and must not eagerly serialize the
external v1 JSON context. Caller-relative Unicode/space paths, and Unix
non-UTF8 operands/cwd, remain possible for native fmt/root help. External
providers retain their existing absolute UTF8 context encoding errors. Include
one real Unix preservation control against an eager-context refactor in S02;
do not manufacture a new encoding protocol or test farm.

Proof distinguishes architecture from observationally identical formatting:
actual registered-handler execution must return to the shared host without a
legacy formatter callback; review excludes the old central path. Cold public
controls preserve user behavior. S01 merged-order controls fail the old binary;
no new debug CLI or hook-only test machinery is added to expose internals.

## Baseline, roles and authority

Task source: `codex/cli-command-catalogue`, existing attached checkout
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/worktrees/cli-plugin-onboarding/lang`,
initial7a5db68775731931c081119860bc5557715a4cdc/tree3533955391cfd259c95e7c7e3f5613b960f708fa,
clean and now equal to fetched GitHub release. Shared release/source/outputs
belong to the other stream: do not mutate them. Old Arc06 refs/evidence stay.
Planning is `.worktrees/planning`; initial own packet uses refreshed
1c399e58de6879659bdfa62edae07cb9fdb5fe27, preserving remote equivalents,
other project records and the two preexisting S04 untracked prestates.

| Role | Existing context | User-selected model/settings |
|---|---|---|
|CDC/co-design/planning and independent slice review|`/root/cdc_arc06_finish`|OpenAI GPT-6.1-Sol, high|
|CC implementation|`/root/cdc_arc06_finish/cc_final_integration`|OpenAI GPT-6-Luna, high|
|Final independent arc composition|`/root/arc06_final_review`|OpenAI GPT-6.1-Sol, high|

Reuse these contexts; no additional contributors. Root reviews this first open
set before dispatch. CC gets exclusive named source/index/build/test leases
only after explicit handoff/readback; serialize review output use and return
leases before long closing appends. CDC owns slice verification/close/retro,
arc assembly/retrospective and project bubble-up; final verifier independently
checks composition. Preserve failed attempts and per-slice five-correction
limits. Supporting evidence uses each owning slice's `artifacts/` only when
needed; no readiness/export/archive framework or prefilled close records.

Local task commits are authorized. Before EACH source commit, root verifies
fresh GitHub/local-release facts and coordinates any actual overlap. No
stationary-tip prerequisite; immutable proof retains its identity. Root owns
network/rebase/final transport and protected incoming work. Use named paths,
`git commit --only`, full literal body files and adjacent Codex/Billo AI trailers;
protected codehome mutations escalate up front. No blanket staging or force.

Arc06 remote permissions/witness limits do NOT apply. Root's concrete af817
reviewed-payload disposition/actual ff/nonforcepush and normal6job CI are now
recorded in its delivery artifact under persistent release/whole-arc authority.
Contributors gain no remote permission or old witness budget. Future work needs
its own applicable scope. Existing normal source
push triggers six Ubuntu jobs (including ignored Rust integration, bundle-size
and publishing tests); no new workflow or VM survey. Prepare all independent
local work first and leave unavailable proof explicit, never call old CI green
for this architecture. Whole Arc07 close requires its ledger gates or an
explicit Operator disposition, not an inferred release promise.

No Python execution. All authored helper/validator/evidence/orchestration/JSON
logic must be Lykn; direct native CLI and actual product Rust tests are proper.
No retry/sleep/serialization workaround, skipped test, weaker assertion or
permission widening. No book writes or final-book alignment claim; commands
retain their spelling, full book rewrite remains Arc12 and UAT stays held.

## Version history

- v1.0 — 2026-12-14: closed9/9/children16of16, sourceaf817 delivered/pushed,
  normalUbuntu6of6/physicalnative5 and freshcanonicalendpoint0; sole finalPASS,
  completeCDCclose/retro/parent3rowbubble. Later arcs/book/humanUAT stayheld.

- v0.4 — 2026-12-14: S02 local6done2open ataf817, fullmake0/independent12native0,
  used1/5 fixture correction; children14done2open16, arc1done8open9. Linux physical
  case and formal close/composition/delivery remain explicit; no later arc begins.

- v0.3 — 2026-12-14: detailed S02 open set issued from accepted9ff; static
  parser/handler registration, native-before-typed conversion and shared typed
  outcome execution, exact8sourcepaths/cold/native-context proof. No rows close.

- v0.2 — 2026-12-14: S01 closes8/8 at9ff after correction1/5, actual current
  fullmake0 and independent9/native0; arc1done8open, S02 next. Original failures
  and evidence limits retained; final platform/composition/delivery remain open.

- v0.1 — 2026-12-14: user accepts core/native boundary; root approves two
  useful slices and static help preservation policy. Initial S01 packet opens
  on current7a5; implementation, platform and integration remain unexecuted.
