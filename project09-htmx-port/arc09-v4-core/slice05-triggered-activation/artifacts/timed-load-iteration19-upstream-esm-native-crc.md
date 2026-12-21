# Iteration19 upstream ESM native receipt reconciliation

## Scope and evidence

Reviewed the retained originals under `/private/tmp/lykn-p09-s05-timed-run04.5TS15Fur/upstream-esm/`, cases `t01`–`t14`: each original `health.json`, `view.json`, `full.json`, headers, and adjacent `prefix.stdout`/`prefix.stderr`; both held cases also retain `held-view.json` and headers. This was offline review only: no HTTP requests, browser actions, retries, or source changes. The root operator's browser/clock/event observations remain distinct from server JSON.

The frozen operator packet is `/private/tmp/s05-timed19-native-operator-packet.md` (SHA-256 `631a2fce7843ccffcf77bf4b4fe01e4991e8e8841d138cd81fb7b58864885044`). The run identity is `mode=upstream-esm`, nonce `s05t19-uesm-001`, with run IDs `s05t19-uesm-t01` through `-t14`. Each case's view identity, scoped count, tag list, global start/count, and no-hold/failure/retirement state match the packet's row. The adjacent retained prefix results pass cumulatively at 3, 5, 7, 9, 11, 12, 13, 15, 18, 22, 24, 26, 27, and 29 attempts/arrivals.

| Case | Scoped apps / tags | Cumulative attempts and arrivals | Final server view |
|---|---|---:|---|
| t01 delay-reset | 3: C, D, E | 3 | responded/2; no hold, waiter, timer, failure, or retirement |
| t02 throttle-tail | 2: A, C | 5 | responded/1; clear |
| t03 throttle-submit | 2: A, S | 7 | responded/1; clear |
| t04 cross-default | 2: S, R | 9 | responded/1; clear |
| t05 cross-replace | 2: S, R | 11 | responded/1; clear |
| t06 cross-filter | 1: A | 12 | responded/0; clear |
| t07 hx-on-independent | 1: A | 13 | responded/0; clear |
| t08 every-preserves-delay | 2: every, input | 15 | responded/1; clear |
| t09 poll-adjacent-direct | 3: poll1, poll2, restarted | 18 | responded/2; clear |
| t10 poll-spaced-force | 4: poll1, poll2, click, restarted | 22 | responded/3; clear |
| t11 poll-swap | 2: poll1, replacement | 24 | responded/1; clear |
| t12 startup-load | 2: immediate, delayed | 26 | responded/1; clear |
| t13 pending-force | 1: P | 27 | responded/0; clear |
| t14 pending-cleanup | 2: cleanup-held, replacement | 29 | responded/1; clear |

For t11 and t14, the retained pre-release view is `held/0`, with one scoped attempt and arrival, `heldOrdinal=0`, waiter and timer true, and exactly the original ordinal-zero slot/tag. The final view after the single Release has two scoped attempts and arrivals, the expected held/replacement tags, no held ordinal/waiter/timer, and no failure or retirement. t11 final health is 24/24, controls 387, runs 11; t14 is 29/29, controls 483, runs 14. All full/view response headers show HTTP 200 JSON. The t14 full archive is 93,837 bytes (SHA-256 `3e4c9f583920554d7e9d06f333071bf041a8b7cfc2f9525ed3737a5972aa6652`); its final view hash is `f6e7fedbb6dc5d40ac43347c0cae7f9767a3f76b3594a2fca7c74c035515cb73` and health hash is `e629729a718d261d7378820ba8c4d1f8f73ef56298fd3bb309fa7102dcd537c4`.

The retained `full.json` archives contain server-side attempted and accepted request records and cumulative controls. The known receiver’s accepted-arrival predicate validates the required method, route, query, body, and headers before an arrival is counted; these counts and the observed packet row tags agree. The full archives are not browser ACK traces. Root separately reported all 14 browser cases passing, one Start per ordinary case, no Start for startup-load, and one Release after each real held view; own consoles were empty. The two held cases also had matching ordinal-zero advance responses per root's native observations.

## Confirmed trace evidence gap

Static inspection of the exact served host JS `trigger-timed-host.js` shows `continuePollSwap` calls `releaseHeld(state, "release-poll")`. `releaseHeld` performs the matching POST and checks the bounded JSON echo, but it does not emit `advance-started` or `advance-settled`, and does not record a rejection or failure state at settlement. `sendHeldAdvance` is the helper that emits those records; pending-cleanup uses it, but poll-swap does not. Thus t11's successful release is functionally guarded and the raw app/prefix evidence remains valid, while the approved per-advance initiation/settlement evidence is incomplete for t11. This is an evidence-contract gap, not a mismatch in the app count or a demonstrated false PASS. The approval requires both advances to expose actual initiation identity/time and response/echo or rejection with the then-current failure flag. No source change or further native action was made here.

No server exit or listener-retirement conclusion is made in this receipt; those lifecycle facts belong to the operator's retained process/stop evidence. No candidate, classic, or later-mode claim is made.

## Root primary reconciliation

Root's independent mode primary is `/private/tmp/s05-timed19-ue-native-primary.md`, SHA-256 `4beca03858866d8e08a861102f65936402bc7cb0b75998fa88d019c90e844437`. It independently records the exact frozen 32-file manifest and actual host output, ordered zero-state guard, all 14 in-app-browser `PASS` outcomes, final `29/29/483/14` health, and empty per-case error/warning console queries. It also records the actual browser timing/event/ref/phase witnesses: t01's measured A/C bracket; cross-row S signal and request identity through five lifecycle phases and quiet samples; t07's actual form keyup and six probes; t11/t14 one real release each after held ordinal-zero waiter views; t12 navigation-only load sequence; t13's ordered force boundaries; and t14's cleanup bounds/direct detached guest witness. These root-only browser observations are not fields in the server JSON. The root primary records two stale closed-tab bridge reads during the held cases; the same existing live held documents were recovered by URL before their one Release action, with no repeated stimulus or app request.

The primary corrects the mode-state wording above: upstream ESM was launched and completed; upstream classic was guard-only at zero state and stopped before IAB; candidate ESM and candidate classic were never launched. It reports stop evidence separately. No unreported PID/exit/listener result is inferred in this CRC.
