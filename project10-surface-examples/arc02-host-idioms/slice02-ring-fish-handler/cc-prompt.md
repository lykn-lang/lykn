# Implement the last three portable LFE examples

Read this assignment, the slice plan, ledger, and current source AGENTS.md.
Read the three relevant inventory entries and the full locally pinned LFE
`examples/ring.lfe`, `examples/object-via-process.lfe`, and
`examples/joes-fav.lfe` at `0aa820e93bb592a821fe0a50b1db7e8926e56b30`.
Preserve each original path, authors, copyright years and complete applicable
notice. The handler example keeps both Joe Armstrong's 2013 original and
Duncan McGreggor's 2013–2020 LFE attribution. The primary account of the
behavior-change lesson is
[My favorite Erlang Program](https://joearms.github.io/published/2013-11-21-My-favorite-erlang-program.html).
Use a new local Lykn illustration of that idea, with no copied web prose.

Read the relevant source Lykn guides on closures, surface async and host
interop. Follow the accepted `(async` wrapper on its own line with the
whole function indented underneath. Inspect the approved message-channel
and counter examples for native `MessageChannel`, event payload, one-time
listeners and explicit `finally` cleanup. The demos remain standalone.

Verify clean source at exact `6d71fa0c6687bd684b8ea53789678a5dad0ad79a`
on `codex/project10-surface-examples` in the existing managed worktree
`lykn-project10-surface-examples/lang`. Own only the three new paths below.
Other work exists, including fourteen golden files. Preserve it. Keep
linear Git history. Use no new server, external service, package,
worker, virtual process layer, compatibility code or dependency.
Discard and report any lesson that truly needs new infrastructure.

## Exact runnable lessons

- `examples/surface/message-ring.lykn`. Create three real in-process
  MessageChannels as the directed A → B, B → C, C → A links. Wire each
  incoming port to its handler and its outgoing link before starting the
  message. Inject a single plain message at A with six hops remaining
  and an empty trace. Each handler appends its own node and decrements
  the remaining count, forwarding through the corresponding port
  only when hops remain. Resolve on the sixth handler, C. Close all
  six ports in cleanup. Print exactly
  `{"hops":["A","B","C","A","B","C"],"remaining":0}`.
  The trace must come from the actual native delivery sequence. This
  is a finite topology demonstration, with no benchmark or BEAM claim.
- `examples/surface/fish-messages.lykn`. Own a fish's child IDs in a local
  receiver callback, addressed through a native MessageChannel. Start
  as Carp, id `carp-1`. Send a count query, a reproduction message
  adding supplied child ID `carp-2`, then an info/readback query. Await
  actual replies in order, registering one-shot listeners before
  each send. The recorded child and final ID/species come through
  the replies, and the final count is derived from the updated state.
  Close both ports in cleanup. Print exactly
  `{"before":0,"child":"carp-2","after":1,"id":"carp-1","species":"Carp"}`.
  Keep the callback's state local. No separate child processes or RPC framework.
- `examples/surface/handler-replacement.lykn`. Create a local dispatcher
  whose methods close over one current function, initialized to echo
  a string. Dispatch `"hello"` to it, replace its current function with
  an uppercase handler, and dispatch the same string again through
  the same dispatcher. Use a small cell or closure for the replacement
  boundary. Print exactly `{"before":"hello","after":"HELLO"}`. Keep
  the first-class function lesson and explain the local adaptation.
  The separate factorial example already covers arithmetic.

Use real ports with native methods and their actual receiver.
Use ordinary typed helpers and readable hand-authored wraps. Include an
exact repo-root invocation and explanation in each header. Do not add an
in-source watchdog for the finite demos. Check real completion and use
normal tool time bounds for diagnosis. Keep compiler diagnostics visible
if they occur. Avoid fake uses of names to silence diagnostics.

## Verify and return

Use Deno 2.9.6 at
`/private/tmp/lykn-music-theory-toolchain-99a09c7f/runtime` on PATH and
the real current release compiler at
`/private/tmp/lykn-p10-starter.Tzl6i6ac/candidate-clean/target/release/lykn`,
already built at the rebased source pin. Use a private DENO_DIR. Run
`check`, `lint`, and `run` on all three files and retain stdout,
stderr and actual exit. No added Lykn or Deno permission flags.
Preview formatting in stdout mode and confirm source hashes stay
unchanged. Verify the fourteen approved hashes and the exact diff.

Commit only the three new sources locally with normal hooks, existing
Git identity and both required trailers. Send exact SHA promptly with
the RH-01–04 row walk, diagnostics, test outcomes and any concerns.
CDC runs the full gate and reproducible seventeen-example composition
separately. The independent reviewer covers exact-source focused review.
The Operator reviews the outputs before they become #10 goldens.

Use Lykn for authored helper, validation, orchestration, evidence
processing, JSON and command construction. Shell is for direct
invocations and simple lifecycle. No Python execution, mocks, fake
substrates, new infrastructure, Git identity changes, external actions
or formatter edits.
