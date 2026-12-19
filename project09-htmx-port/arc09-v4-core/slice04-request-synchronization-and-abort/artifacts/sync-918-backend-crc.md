# S04 sync iteration03 CRC (no-fix)

## Frozen identities

Source home: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x`, branch `codex/project09-arc09-core`, commit `918b3204ebaa11dc0fd04beb28767badda41e5d4`, tree `05964ff37dfc638154fc6e5683931324b335eabb`, parent `303aeb32227b6308715321a359160b843d88373a`. `git status --short` was empty. The three assigned Lykn sources and generated files matched supplied hashes:

- `examples/htmx-v4-host/fixture/sync-server.lykn` `9821d975981663bd6c5a4980ada497f6427eb40ad8fa31ba52a6534def52a28a`; generated `target/lykn/build/htmx-v4-host/sync-server.js` `7800e255cff29b958a445de4a30c93599c7f4c5f9531db40b6830b01c5514451`
- `.../fixture/sync-host.lykn` `16cfb77200f812395a1effdd3ecf4244b309bfc00cec05fb1bd4223cb58ae0e8`; generated `.../sync-host.js` `672240cbcb99daa1d7b3be88721b77c8f32ad18ca7f4027906f6d869af4e25d1`
- `.../fixture/sync-protocol.lykn` `e87d49918d2457b30a24e5cd03f973fac5f7ba037cbc6290269d43846369820f`; generated `.../sync-protocol.js` `05391fcf8a588034b1d3fd5febf698d7515c6813bfd920f7da51188b33c80e51`

I made no source changes. This is a focused review of the three corrective files, not a whole-slice or RF acceptance.

## Independent actual protocol reproduction

Working directory: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4-host`.

Server argv: `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run -A target/lykn/build/htmx-v4-host/sync-server.js 8152 /private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream/dist /private/tmp/lykn-p09-s04-stage.CBf9HG/candidate /private/tmp/lykn-p09-s04-stage.CBf9HG/classic.js`.

Client argv: `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run -A target/lykn/build/htmx-v4-host/sync-protocol.js http://127.0.0.1:8152`.

The server listened on `127.0.0.1:8152`; the real client exited 0 and returned `status=protocol-pass`. Its output reported actual stale B1 retirement while B2 was held at ordinal 2: stale retirement status 409, arrival count 3, B2 still held at ordinal 2; ordinary B2 release returned 200. Failure discriminator: wrong nonce 400 with A/B still held and two timers; correct failure gate returned 200, held requests A and B returned 503, timer count and held-ordinal map became zero, later C returned 422. Other returned protocol steps included real held response 200, wrong body/header/method/current URL rejection, real AbortError from retired requests, and unknown nonstatic request counted/returned 404.

The expanded protocol JSON was emitted to the tool transcript, which was truncated for display; I did not preserve a complete raw stdout file. Do not treat this receipt as a full raw-response archive. I stopped the owned server with Ctrl-C (process exit 130); subsequent `lsof -nP -iTCP:8152 -sTCP:LISTEN` returned no listener. Server shutdown printed Deno's legacy Request.signal warning; no claim about TCP disconnect or signal state is made here.

## Source contract review

In `fixture/sync-server.lykn`, `/sync/advance` checks the registered run, exact query/body/stage/header, integer ordinal, nonterminal state, then requires both a current waiter and `heldOrdinals[slot] == supplied ordinal` before deleting either entry or settling the waiter. The response echoes the ordinal. Each real arrival stores its monotonically increasing ordinal in the per-slot map. Waiter settlement clears and deletes its timer; timeout deletes the waiter/timer and resolves deadline. The failure gate marks the run failed before iterating current waiters; settling each waiter invokes the same timer cleanup and removes the held ordinal. Later application admission is guarded by failed state.

In `fixture/sync-host.lykn`, advance obtains the live server view, selects the last observed ordinal for the requested slot (the actual current repeated B), sends it, and validates the response echo. Retirement waits for a view containing the retired slot/ordinal. Terminal failure sets its guard before disabling controls, aborts saved native requests, then invokes the strict failure-retirement gate; action/finalization paths check the terminal guard.

In `fixture/sync-protocol.lykn`, the repeated-slot case exercises A, B1, B2; submits B1 ordinal 1 while B2 ordinal 2 is actually held; checks 409 and unchanged held B2; then releases B2 and checks its 200 response and B1 retirement receipt/ordinal. Failure case exercises concurrent held A/B, a wrong-nonce no-mutation control, authorized retirement, and rejection of later C.

No additional confirmed contract blocker in these corrective paths. Regular lint/build claims remain the author's reported results; I did not rerun them. This reproduction does not establish native browser behavior, full host integration, all eight RF rows, or S04 acceptance. All eight RF rows remain OPEN.
