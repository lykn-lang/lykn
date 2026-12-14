# Source promotion — bounded fixture repair08

2026-12-14. Same Luna6/high CC and sole Sol6.1/high reviewer, retained07 and
prior contracts/intake. Root authorizes this exact test-fixture correction
within ongoing source promotion, not a new feature/slice or budget reset.
No product/workflow/book/helper change. Existing acceptance counts/human-open
endpoints retain their earlier evidence; normal release CI is currently RED.

## Actual failed input and exact scope

Root fetched current GitHub release and verified unchanged
a6db990f0c0aff52c24b901abec7a4b07e46c0db/tree
18cbe672c5f0b0ac7642a4ffc8e85f0a289597b1. It synchronized the clean dedicated
v7 task branch from e974 to publisheda6db by native zero-commit rebase; tree
unchanged, no task patch rewritten. Verify exact current HEAD/status before
editing. Root owns network/final release reconciliation; no CC fetch/push.

Actual normal run49334924259 failed3/6: main tests and publishing have15
plugins_add tests with14 pass/1 fail; Layer2 has13 pass/2 fail. In every
generated-provider case all4 generated tests PASS, but ANSI escapes interrupt
the exact plain `ok | 4 passed | 0 failed` assertion at plugins_add.rs:87.
Layer2 additionally fails registry offline-precondition process spawn atline51
with Linux ETXTBSY (code26): fs::copy's writable executable descriptor can be
inherited by a parallel fork. Lint/docs/bundle-size jobs pass. Preserve the
official failed archive/structured metadata and original red populations;
no product assertion failed or broad green normal-CI claim is inferred.

Edit ONLY `crates/lykn-cli/tests/plugins_add.rs`, exactly THREE fixture methods
`Fixture::new`, `run`, `run_with_env`, with TWO mechanisms already used by
neighbour `plugin_create.rs`:

1. In `new`, Unix uses external `Command::new("cp")` with existing source/
   destination, stdin null, captured output and existing `success(&copy)`.
   The comment should explain inherited writable descriptor/ETXTBSY. Preserve
   non-Unix `fs::copy` fallback, temp-root/cold-cache isolation and lifetime.
   No symlink/shared executable path, retry, sleep or serial test execution.
2. In BOTH child-command helpers set `NO_COLOR=1` and remove `FORCE_COLOR`,
   matching neighbour's fixture boundary. Preserve selected fixture env value,
   DENO_DIR, removed plugin context, cwd/argv/stdin/status handling. Current
   run_with_env callers set only ARC06_SECRET; no color-test contract is lost.

Retain ALL15 test bodies/assertions, particularly the exact generated4-pass
string. No ANSI-stripping/looser assertion, ignored tests, test-thread cap,
global env mutation, cache warming workaround, workflow/tool/version/permission
change, product runtime policy or copied helper architecture. Relevant intake
is only this compact08, the three methods/assertion and neighbour's exact
copy/env pattern already inspected by root/CDC. No source corpus reread.

## Ordered execution and return

Read/ack the exact input/repair. After acceptance root transfers exclusive
source/index/Git authoring for that ONE path plus BUILD/TEST outputs; root
freezes its source writers through CC then sole review. All protected-codehome
mutations require_escalated UP FRONT. No network action by CC.

Implement/format the minimal one-file fixture delta, inspect actual diff and
commit ONLY that named path with literal full message FILE
`/private/tmp/lykn-cli-plugins-fixture-repair-message.txt`; verify actual
adjacent Codex/Billo AI trailers. No history rewrite/reset/force or other source path.
Then run ONCE normal-parallel full affected target with inherited color stress:
`env FORCE_COLOR=1 cargo test --locked --all-features -p lykn-cli --test plugins_add -- --nocapture`.
Do not set parent NO_COLOR or remove parent FORCE_COLOR: helpers must isolate
the children. Preserve actual15 selected/0 failed/0 ignored/0 filtered and
native result; a new failure stops affected work, no retry loop. Native fmt/
diff check is appropriate; do not repeat fullMac/book/render for this fixture-
only delta. Normal unchanged six-job release CI remains the required full gate.

Capture/store COMPLETE original native exec/poll result objects before display;
no stdout-only scalar loss or rerun to repair printing. Append exact causal
failure/fix/ref/diff/argv/cwd/env/native receipt to existing
final-integration-execution.md and directly needed
`final-integration-fixture-*` raw. No new report/archive/framework. No Python
execution; authored helper/orchestration/validator/evidence/JSON logic must be
Lykn, not Python/Node/JS/Ruby/shell-as-logic. Native direct CLI needs no helper.
Return ALL source/index/Git/build/test leases promptly before a long append.

Sole reviewer owns immutable one-file diff/assertion preservation, external-copy
process and both env boundaries plus bounded affected original failing controls
as needed. Root owns latest-GH checks, authorized rebase/FF normal release push
and all six normal CI outcomes. No new witness or approval loop. Do not call
source promotion complete until the actual replacement normal run is disposed.
