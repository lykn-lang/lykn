# Slice03 approved two-binding lint cleanup

2026-12-18. Execute `arc09-v4-core/slice03-extension-and-response-host/cc-prompt-iteration11.md`,
predecessor10. Operator explicitly approved: “Delete just the two duplicate
bindings and rerun make check. If independent review passes, close Slice03 and
keep truckin’ through Arc09 in the same Autonomous Mode!” This is the SECOND
explicit post-limit correction, after five actual returns and approved09;
no counter reset or further repair authority. All8 RFs remain OPEN until complete
independent acceptance. Standing endpoint is Arc09 only, no Arc04/integration/push.

Same requested Sol6.1/high CDC `/root/htmx_v4_cdc`, existing explicit GPT-6
Luna/high CC `/root/htmx_v4_cdc/v4_a09_s03_b_cc`, distinct no-fix explicit GPT-6
Luna/high CRC `/root/htmx_v4_cdc/v4_a09_s03_crc`. Root exclusively owns IAB;
CDC owns canonical planning and the final make-check command/capture.

## Exact source and implementation

Use existing app worktree project09-arc09-core/0.6.x, branch codex/project09-arc09-core,
clean at d0fc91e26bccb57dc633d8caab341cd01812b205/tree11c293975bb440ac773114d7e4e4ae82dbe296bb.
Recheck actual status/worktree/HEAD, preserve others: you are not alone, never
revert/stash/reset their edits or use the unrelated attached checkout.

Edit ONLY `examples/htmx-v4-host/fixture/response-server.lykn`. Delete exactly
the following TWO inner bindings in handle-application's valid branch:

```diff
     (do
-      (bind page-url (parse-current-url entry:hxCurrentUrl))
-      (bind nonce (if page-url (page-url:searchParams:get "nonce") ""))
       (bind case-key (template run-id ":" case-id))
```

Reuse existing outer page-url/nonce at352–354 and keep `:nonce nonce` unchanged.
No other character/path change, rename, suppression, status/body/ACK/bound/oracle
adjustment, fixture/runtime/docs/config/lock change or generated edit. No new
test or browser/protocol run. Needed scope outside these lines is a blocker.

All authored helper/script/orchestration/validator/evidence/JSON/command logic
must be surface Lykn; no Python execution or temporary exception, handwritten
JS/Node/Ruby/Fennel/jq/shell-program logic, fake CLI/service/Fetch/host/harness,
second implementation, synthetic events/clocks, or generated-output edits.
Direct native real CLI/Git/rg/hash/parser/file lifecycle remains allowed.

## Intake, affected gates, return

Read this complete prompt, current slice-plan/ledger and
artifacts/iteration10-open-handoff.md plus
artifacts/response09-server-shadow-lint-diagnosis.md. Required source guidance:
AGENTS, skills/lykn/SKILL.md Bindings & Mutation,09 anti-pattern shadowing/lexical
scope sections; reuse existing full05/08/09/10 contracts/guides, reload any absent
before dependent work. Relevant rule: immutable bind values already in scope
must be reused; no unnecessary inner shadow. CDC and CRC inspected the complete
handler/callee: expected-case? is synchronous/read-only and no await/mutation
intervenes, so the redundant parse yields the same nonce. This is the concrete
implementation route and retention argument, not permission to alter policy.

Use unchanged compiler ea355b05, Deno2.9.6 b3ac3bd2, esbuild58d14435, explicit
cwd/PATH/owned S3 cache. Run fresh focused real source check/lint, normal compile
and actual example build. Inspect emitted entire handleApplication/nonce map
chain: one outer parse, same nonce used, exact rejection/status/ACK paths intact.
Preserve raw commands/exits/stdout/stderr/warnings; no tool bootstrap or bypass.
Commit EXACTLY this source path locally with git commit --only and both adjacent
AGENTS Co-authored-by trailers, no identity change. Return promptly exact source/
tree/normal-server hash/diff and gate paths/exits; archive packaging must not
delay review/full gate. Do not run full make check yourself; CDC owns ONE fresh
exact-final-tree full gate after the corrected committed candidate is ready.

CRC independently checks the exact delta/emission and reviewed STATIC equivalence.
The four passing native modes/real backend protocol retain original source/run
provenance; no browser/protocol replay is needed for this exact equivalent deletion.
Do not relabel retention as a new execution or overwrite roots01/02. The failed
makecheck2/raw logs and all previous failures remain preserved. Tests were UNRUN,
not passed; they must actually run under the new full gate. On another real
failure stop and report, no automatic additional repair. Close/retrospective and
normal S04 opening require independent whole-row acceptance; no S04 source now.
