# Implement the first host-idiom batch

Read this assignment, slice plan, ledger and source AGENTS.md in full. Read
the relevant project scope and host rows from the Project 10 source inventory.
Read the complete pinned LFE originals `http-sync.lfe`, `http-async.lfe`,
`messenger.lfe`, `messenger-back.lfe` and `ping-pong.lfe` at
`0aa820e93bb592a821fe0a50b1db7e8926e56b30` in `~/lab/lfe/lfe/examples`.
Keep each origin, its exact author and dates, and the applicable complete
notice text. Tim Dysinger's ping-pong file has its own MIT-style notice and
must retain it. Read the Lykn skill, surface forms, anti-patterns, and
`docs/guides/07-async-concurrency.md` on async functions, callbacks to
promises, top-level await, and Promise.all. Earlier same-file demos proved
real native MessageChannel and Fetch on a data URL.

Own only the three new files below on `codex/project10-surface-examples`
at `80fe82097e211a8db8aefca6ca54f0c012f8cb84` in the existing managed
`lykn-project10-surface-examples/lang` worktree. Check exact source pin
and clean scope. Other agents will operate separately. Preserve all
eleven earlier goldens and everyone else's paths. Use only existing
surface forms and real native Deno or JavaScript APIs. No browser app,
worker, remote/local service, new dependency, test machinery,
compatibility layer, supervision or process emulation. If a lesson needs
new infrastructure, report it for disposition. Keep all files standalone,
with an exact repo-root invocation in a comment.

## Specimens and exact behavior

1. `examples/surface/fetch-sequential-and-concurrent.lykn` combines the two
   LFE fetch lessons with asynchronous JavaScript. Use native Fetch over
   three deterministic data URLs whose bodies are `"first"`, `"second"`,
   and `"café"`. One function awaits each fetch/body completely before
   starting the next. The other calls the read function for the input
   URLs before awaiting the aggregated `Promise:all`. Preserve input
   order in both. Print exactly
   `{"sequential":["first","second","café"],"concurrent":["first","second","café"]}`.
   Distinguish these paths in the source. No timing assertions, external
   HTTP claims or server. The fixture uses real Fetch on local data URLs.
2. `examples/surface/message-channel.lykn` combines the one-way and reply
   messenger examples. Use a real native MessageChannel and real
   MessageEvent data. Send `"hello"` from one port to the other and
   record the received value. Then send `"ping"` to the receiver, which
   posts `"pong"` back through the opposite direction. Register listeners
   before posting and use one-shot listeners for these finite operations.
   Print exactly `{"oneWay":"hello","request":"ping","reply":"pong"}`.
   The values must come through the ports. Close both in cleanup
   (a supported `try/finally` if practical). Do not add cross-process
   addressing or a general RPC helper.
3. `examples/surface/message-counter.lykn` adapts ping-pong's server
   state using one native channel. Register one receiver callback that
   owns a local cell count. The client sends and awaits two `"ping"`
   requests in sequence. Receive counters 1 then 2 through the reply
   port and print exactly `[1,2]`. Place the response listener before
   its request, use one-shot client listeners, and close the two ports
   after the demo. Keep state and handler small. Discard OTP lifecycle
   machinery; distinguish local event handling in the comments.

Prefer short typed functions and make actual awaits and message lifetimes
readable in hand-formatted output. Using native computed-member calls with
a bound receiver can avoid baseline false unused-member advisories. Keep
existing diagnostics visible if they remain; no fake use sites.

## Verify and return

Use the pinned real release CLI at
`/private/tmp/lykn-p10-starter.Tzl6i6ac/candidate-clean/target/release/lykn`,
Deno 2.9.6 in `/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime`
on PATH and a private DENO_DIR. Verify real check, lint and run for all
three, exact stdout and timely process exit. Record command exits and
stderr. Hosts need no added Lykn/Deno permission flags. Run read-only
formatter previews and compare source hashes before and after.
Run `git diff --check` and commit exactly the three new files with both
repo trailers and existing Git identity. Send the exact SHA promptly,
then the FC-01–04 dispositions. Independent reviewer reruns the
behavior/layout; CDC runs full `make check`. Golden adoption remains
pending the Operator's review.

Use Lykn for authored helper, orchestration, validation, evidence-processing,
JSON and command-construction logic. Shell is for direct commands and
simple filesystem lifecycle. No Python execution, fake substrate, mocks,
new infrastructure, Git identity changes, external actions or #10 changes.
