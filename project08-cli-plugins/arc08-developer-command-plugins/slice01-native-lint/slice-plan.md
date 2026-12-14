---
slice: slice01-native-lint
arc: arc08-developer-command-plugins
project: project08-cli-plugins
status: closed
version: "1.0"
---

# S01 — native lint

[Arc](../arc-plan.md); [ledger](ledger.md). Current initial source
d5dba507541ceca8a9615d9040c53ef8338bbe6b/
tree6ee599195ce1355c85f7a61de9d009eeab7f037a
in assigned `codex/cli-developer-commands` task checkout, not release home.
Replace legacy lint routing with real native registration while keeping the
unchanged pre-expansion Rust lint engine and exact public contract. This makes
the next developer command a genuine shipped provider in the ordinary binary.
Reviewable local task candidate is the slice delivery; root owns later release
transport, actual Linux/final arc platform and canonical binary gates.

Implementation and falsifiable controls are fully specified in
[current assignment](cc-prompt.md). No held product choices. Source inspection
covered main's Args/dispatch/cmd_lint, shared catalogue/native fmt and existing
p11 corpus. Readiness: recipe names all wiring/removal sites, String format
validation timing and cwd/display separation; native handler return rejects a
relabelled legacy route; public exact stream/status controls preserve behavior.
Rust CLI-05 supports Args derive, CLI-16 preserves numeric statuses and CLI-55
supports returning rather than deep exit; CLI-34 supports real-binary tests
(use existing std::process conventions without adding assert_cmd). Existing format validation stays in handler
for byte/status compatibility despite the generic advice to validate in Clap.

Source paths: `crates/lykn-cli/src/main.rs`,
`crates/lykn-cli/src/command_host/mod.rs`,
`crates/lykn-cli/src/command_host/native/mod.rs`, new
`crates/lykn-cli/src/command_host/native/lint.rs`, new
`crates/lykn-cli/tests/native_lint.rs`, `README.md`,
`docs/guides/15-lykn-cli.md`. Read engine/corpus; do not change rule semantics,
fixtures or generated snapshots. Source build/test lease belongs CC only after
root/CDC handoff; return before independent checks. CDC handles planning.

Current review: CLOSED8/8 at3c4c0922/treeffdbfbe7 after1/5 correction.
[CDC PASS](cdc-verification.md), [close](closing-report.md),
[retrospective](cdc-retrospective.md). Actual correction forced-colour7/native0
and unchanged initial14 controls retained; fmt/clippy0. Fullmake stays scoped
tofbef dirty bytes; final Arc08 current full/Linux/delivery gates remain open.
Earlier HELDfbef fixture findings are preserved in verification/history.

Durable raw results and concise intake/execution evidence live in `artifacts/`
when needed to preserve actual outputs; `closing-report.md` supplies row walk,
artifact inventory and bubble-up. Independent `cdc-verification.md` and
`cdc-retrospective.md` close the slice. All8 done, corrections1/5.

## Assignment history

- 2026-12-14 initial `cc-prompt.md`, predecessor none: root full-packet review
  PASS. Current assignment is this prompt, ISSUED on root planning-commit
  handoff at c61b1daf36b25bc11a6dd6419c5978b52b14a7c2; root post-commit GO
  received. Exact selected CC `/root/cdc_arc08/cc_arc08` spawned after current
  catalog check; intake/readback precedes CDC's source/build/test lease transfer.
  Pre-issue source refresh af→d5 changes14 incoming paths, none in S01's
  inspected implementation contract; no new iteration, corrections0/5.
- 2026-12-14 `cc-prompt-iteration01.md`, predecessor `cc-prompt.md`, issued for
  root's fixed-ref fixture findings; current assignment correction01,1/5 on
  acknowledgment. Now accepted at3c4c after independent affected7/native0;
  initial production proof retained with its original pin.

## Version history

- v1.0 — 2026-12-14: close8/8 at3c4c after one bounded fixture correction;
  complete independent disposition/retro/bubble; final arc gates stay open.

- v0.1 — 2026-12-14: source-grounded initial eight-row contract and packet.
  Pre-issue root refresh/rebase updates current input to d5/6ee; af817 accepted
  dependency evidence remains historical, not validation of the new tree.
