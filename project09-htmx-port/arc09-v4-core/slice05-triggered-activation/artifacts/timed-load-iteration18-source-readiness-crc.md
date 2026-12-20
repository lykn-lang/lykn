# S05 iteration18 timed-host independent CRC

## Verdict

The five approved observer corrections are represented in the frozen host and
its actual normal emission. The 14-row static map is internally consistent with
the retained markup and contract. I found one additional terminal-continuation
defect: a live-view await can resume after `state.failed` and continue to a
stimulus or held-response advance. Keep the native matrix on hold. No source,
generated output, server, browser, helper, or test was changed or run by this
CRC.

## Exact source and emitted output

- Commit `256e3599672d53e5084a5dfca39818e5f193ebc4`, parent
  `c314f912df9847591bae2274f95727bbe48dbd3a`, tree
  `a2b4482888df9a32945ddbe9b8a3d4d91166311e`; worktree clean, sole changed
  path `examples/htmx-v4-host/fixture/trigger-timed-host.lykn`.
- Host source SHA-256:
  `795ba89271abf3ded66361b33d384d97d6525b31be1be0676b41dc1e3439cebd`.
- Actual timed output `examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-timed-host.js`
  SHA-256 `ab29763103df9c40b523b08afa969521be2db73a5d54c3985c2fc544efb4f92c`
  (1408 lines). This is the timed output; the ordinary `trigger-host.js`
  (`c110a0d0…`) is unrelated and was excluded.
- Source and emission hashes above were read directly. Root03’s 32-entry
  manifest at `/private/tmp/lykn-p09-s05-timed-run03.OyfDnp0s/root-tree.sha256`
  has SHA-256 `492ddced28437f16d2de3860df3b98c9745aecc44ba31337a58506d240efb752`;
  `shasum -c` from `/private/tmp/lykn-p09-s05-timed-root03.g3rNAr6L` returned
  `OK` for all 32 entries. The copied timed host output is byte-identical.
- The isolated served-entry command and cwd are retained in
  `/private/tmp/lykn-p09-s05-timed-run03.OyfDnp0s/served-entry-check/`.
  Coordinator reported actual Deno graph-check exit 0; captured check stdout
  is empty and stderr contains the twelve real dependency downloads. Its
  server was retired (session tool exit 1; post-stop listener output empty).
  This proves the served graph resolves, not native case behavior.

## Five-proof boundary and row dispositions

The five iteration18 proofs all reconcile statically:

1. The candidate request context and pinned upstream create the native
   `AbortController`/signal before config (`v4-runtime` request creation and
   upstream `src/htmx.js:386–433`). The host saves the exact submit-S
   ctx/request/source/Event/signal at config and records the same identity and
   `aborted === false` at config, before-request, before-response,
   after-request, finally-request, S quiet, and final R quiet. Emission
   preserves these comparisons at `captureSubmitSignal`,
   `assertSubmitSignalLive`, and `verifySubmitSignalPhases`.
2. Force capture is bounded to the synchronous `process(owner, true)` call by
   `forceCapture` and `forceStart`; six ordered private records bind form and
   statement cleanup/init callbacks to retained nodes. Reinit records are
   scoped from `reinitStart`; the actual form uses before:init, the hx-on-only
   statement uses before:on:init. No timing comparison relies on equal clock
   values.
3. Actual own-property absence is retained: the pre-init callback records
   `Object.hasOwn`, raw `typeof`, raw value, and powered marker independently;
   the assertion distinguishes a real node whose own `_htmx` is absent and
   reads `undefined` from a missing/null node. After cleanup retains the old
   raw object with the powered marker removed. After process returns the same
   connected form/statement nodes have distinct new raw objects and markers.
4. Pending-cleanup stores exact parent/form/statement references and arm times
   while connected. After the real swap, cleanup records compare against these
   saved identities; document lookup is only an absence check. The direct
   listener on the retained statement records privately and is observation-only
   (it is not registered with `{passive:true}`). Trace serialization contains
   scalar fields, not native references or self-cycles.
5. The three-level cleanup order, same old raw identity, marker removal,
   per-node pre-due timing, detached statement direct-event count, paired quiet
   views, and replacement-positive path are preserved.

| Case | Static disposition | Apps |
|---|---|---:|
| delay-reset | C/D/E event and statement identity map, changed-value positive and unchanged quiet | 3 |
| throttle-tail | A leading and C trailing event identities | 2 |
| throttle-submit | input A and submit S identities | 2 |
| cross-default | S then R, S’s five phases and both quiet signal checks | 2 |
| cross-replace | Same ordered S/R and signal checks on its separate replace template | 2 |
| cross-filter | A positive and false-filtered submit quiet | 1 |
| hx-on-independent | A plus same-form keyup and six modifier witnesses | 1 |
| every-preserves-delay | Direct product `every` Event then input Event | 2 |
| poll-adjacent-direct | Initial gate-off ticks, two admitted polls, detach/reinsert without process, force/restart, retirement quiet | 3 |
| poll-spaced-force | Initial gate-off ticks, two polls, click-default positive, restarted poll, retirement quiet | 4 |
| poll-swap | Held ordinal-zero poll and replacement positive | 2 |
| startup-load | Distinct immediate/delayed native load contexts and separate guest diagnostic | 2 |
| pending-force | Old request/guest negatives, one exact force generation, new P positives | 1 |
| pending-cleanup | Held ordinal-zero swap, three retained-node cleanup pairs and detached diagnostic check, replacement positive | 2 |

The expected app vector remains `3,2,2,2,2,1,1,2,3,4,2,2,1,2` (29 total).
The unchanged prelude retains the exact first-config event snapshot and actual
phase capture. Both changed cross rows compare the signal object itself and do
not infer signal state from event order.

## Confirmed additional blocker: asynchronous terminal continuation

`wait-arrival` at host source lines 52–64 checks `state.failed` only in the
loop condition before awaiting `read-view`. If a global error or rejection
arrives during that read, the prelude records it and the host failure handler
sets `state.failed`, disables controls, and begins failure retirement. Once
the pending view resolves, `wait-arrival` can still return its matching held
view without rechecking failure.

This can reach an actual held-response advance. Both `release-held` (source
583–601) and `run-pending-cleanup-release` (source 740 onward) await
`wait-arrival`, then check the stale held view and continue. The cleanup release
path arms the form/statement timers and calls `send-held-advance` (source
603–618) without a fresh failed-state check. If failure occurs during the
pending read after an operator has started that release path, it can therefore
send `/advance` after failure began. `run-poll-swap` and
`run-pending-cleanup-start` can also resume from `wait-arrival` and re-enable
the release button after `fail-case` disabled it.

There is a related continuation in `quiet-view` (source 65–82): it checks
failure after the timer wait, then awaits the final `read-view` and validates
counters without checking `state.failed` or `after.failed` afterward. Its
callers can continue to the next stimulus (notably R in cross rows or the
replacement click in cleanup). The host’s before-request handler prevents a
later Fetch after failure, but it does not prevent the already-scheduled
continuation from dispatching another event/configuration. This is a
terminal-lockout/control-flow gap, not evidence that the backend counters
already changed.

Correction to my first observation: the suspected error-during-finalize
false-PASS path is blocked. `finish-case`’s final awaited view is followed by
the prelude-recorded window-error/unhandledrejection count check immediately
before publication (`trigger-timed-host.lykn:1134–1135`; emitted JS:1083).
The additional blocker is specifically the earlier wait/quiet continuation
paths above.

The smallest prospective repair is fresh failed-state checks immediately after
each awaited live-view read before returning a held view or continuing a
quiet phase, plus ensuring the already-entered release continuations cannot
send the advance or re-enable controls after failure. This is a proposed
boundary only; no edit or further correction is authorized here.

## Gates, retained inputs, and limits

Author return `/private/tmp/lykn-p09-s05-timed-cc18/author-return.md`, SHA-256
`aa6ccb96493102a3a3c6a32b6b64ef79a2960cc266425f67f3ef85116d963266`, records
focused Lykn check/lint, normal build, fresh timed emitted Deno check/lint and
diff-check exit 0. I inspected the actual emitted helper/force/signal/finalizer
chains and confirmed source/output byte identities; I did not rerun those
gates.

Retained exact backend inputs remain unchanged: prelude source/output
`4894f6f37a1cb175f323876346b16ccf1865fa8a3f3fc786bdc7f7f4af9a1008` /
`86431cbb075718c9c804919c0f5128c37c958387a08623a7770b145b315f4d51`; server
`80c6c193a7e3681b22ac297a5a7fde90f88cc9b976ea0e02ae16837675bc5ab7` /
`78c5acb8703c7ff1f8f36d7fe19b43abde282b36a225d03ac7558cfa83e16487`;
protocol `4c017c4fecd4f3e5422a46be38bf576119471f9c7c7abe128c96535edb0c58d9` /
`c495689cb97820f96603b99bd954d2cc940c4c4b55a70b6cc2ef82b863528aed`; HTML
`e9a79d595da2de789989ed04660386be1d804a6d7d53f323e0f5eda7a8d8d566`; reader
`d892ed7f0d7e96a59b103a5346f9b407605f5486fc7458ae66d08b3e64370cf6` /
`ace8eee3111f22376efe52ed2fd5d69c21afc79ccff52f0c931a5b6bd1bab554`.
The accepted final-HTML protocol retry at
`/private/tmp/lykn-p09-s05-timed-cc16/backend-final-html/author-return.md`
(SHA-256 `f5ea04af049c66d01a1b1a03acc62159977251c94990e13694ff469e16a4aea7`)
is applicable by those exact input hashes; it was not rerun for this host-only
observer change.

No native case, full four-mode matrix, package, full repository suite, or
whole-slice acceptance is claimed. The async terminal-continuation defect
blocks native release pending explicit disposition.
