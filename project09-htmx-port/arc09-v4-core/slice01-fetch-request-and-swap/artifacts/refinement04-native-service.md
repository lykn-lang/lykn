# Arc09 Slice01 root-owned IAB run — native service record

2026-12-17. CDC owns native server process; root owns all browser actions.
Source commit: `58f9855c15705562c218521ed1259896855e0fee` on
`codex/project09-arc09-core`. No browser outcome is asserted by this record.

Served cwd:
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/lykn/arc09-s01/served-58f9855c`

Manifest: `served-manifest.sha256`, SHA-256
`a170305401017c52156bc1c5f417bb3e996f78015f880f6d72741b4a48b8cb98`.
Sixteen content files, excluding manifest itself (17 total files).

Actual launch from that cwd (persistent native exec session40415):

```text
env DENO_DIR=/private/tmp/lykn-p09-a09-s01-iab.YSTcdy/deno-cache /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --lock=/private/tmp/lykn-p09-a09-s01-iab.YSTcdy/server.lock --allow-net=127.0.0.1:8139 '--allow-read=/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/lykn/arc09-s01/served-58f9855c' './target/lykn/build/htmx-v4-example/main.js' 8139 './upstream/dist' './target/lykn/dist/htmx' './target/lykn/arc09-s01/htmx-classic.js' > /private/tmp/lykn-p09-a09-s01-iab.YSTcdy/server.stdout-stderr 2>&1
```

Deno2.9.6 was previously independently fingerprinted; no fake CLI or generated
code changes. Cache/lock/log outputs are outside the frozen served content.
The loopback bind used the task-authorized sandbox escalation, with the same
explicit scoped Deno permissions as the reviewed real server.

Startup observations before browser handoff: actual GET `/health` and
`/receipts`, both native curl exits0/HTTP200. Headers/bodies retained as
`start-health.*` and `start-receipts.*` here. Server stdout/stderr contained
`Listening on http://127.0.0.1:8139/`. Receipts had zero application ingress and
empty entries/completions/acks. All16 `shasum -a256 -c` manifest checks reran after
startup and passed. No page, click or browser had yet been opened by CDC.

Independent readiness report:
`/private/tmp/lykn-p09-arc09-s01-crc/final-guard-58f9855c.md`, SHA-256
`c427f09d0e0652b66c43921aadedd3453d2a00891e4700b08d8dc4882f2d9d2f`.
CRC explicitly cleared upstream-classic first only; all RF rows remain open.
Root received exact URL `http://127.0.0.1:8139/?mode=upstream-classic`, ordered
native controls, expected receipt/application denominators and strict stop.
No candidate mode is released by this startup record.

## Actual stopped first specimen

Root's preserved primary `primary-upstream-classic-58f9855c-get-failure.md`
(SHA-256 `838bb6a723901ed06d591fe18f20d6c67743e86508b4c701d055ad43f2d94633`)
records exactly one upstream-classic GET followed by the observed fixture
`phaseContract is not defined` failure before any ACK. No later control/mode,
retry or reload. This is not a passed GET gate or a product/upstream defect.

CDC then performed only the metadata GET
`/receipts?runId=7c036118-db8c-4b24-b734-54cc95f03754`, preserving
`upstream-classic-58f-failure-receipts.{headers,json}` here. Body SHA-256
`8fffae9583a312b134b40dbad8caa686b8a1c492225e919eb7ed964441ea9d35`;
one actual GET/200 completion, zero ACKs, settled cutoff0. Native server was
stopped with Ctrl-C through owned session40415, exit130. Explicit post-stop
`lsof -nP -iTCP:8139 -sTCP:LISTEN` exited1/no listener. All16 original served
manifest content checks passed unchanged after shutdown. Frozen files/manifest,
cache/log and actual failed page are retained; no cleanup or repair occurred.
