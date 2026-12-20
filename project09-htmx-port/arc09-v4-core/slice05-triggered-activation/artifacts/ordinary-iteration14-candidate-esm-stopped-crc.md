# S05 iteration 14 candidate ESM stopped CRC

## Disposition

Confirmed fixture-observation startup gap at E4. The native inputs and request succeeded, but candidate ESM reached the fixture's final E4 predicate without its phase-probe listeners installed. This is not evidence of an E4 product-behavior defect, and the stopped run does not establish the private capture tuple.

## Observed native and backend evidence

- Root's stop report: `/private/tmp/lykn-p09-s05-ordinary-run08.NvR2qW83/candidate-esm/root-native-stop.md`, SHA-256 `74196a5d6f39d07120400202a71d628cb42fb4c0e84f07da2aa1b9086fe16e28`.
- Candidate ESM t01–t11 reached PASS. For t12, root reports three trusted clicks in order: first loser without config/request, first winner with the only `/trigger/app/e4-once` GET200, then the later peer winner without a new config/request. Validate then reached the E4 finalizer failure once; no further action followed.
- Retained t12 view: run `s05-cesm-t12`, case `e4-once-capture`, scoped 1 attempt/1 arrival, ordinal 0, cumulative start 23 and end 24, `failed=true`, one failure retirement, no holds/timers/errors. Strict prefix reports `prefix-ok attempts 23→24, arrivals 23→24`. These are backend/cutoff facts, distinct from root's browser actions.
- The root report says initial candidate trace contains extension-init and ready but no `after:init` for `e4-owner`; upstream ESM traces do contain it. The root did not print or inspect the private E4 phase rows/array.

## Source/emission cause

- The governing startup distinction is recorded in planning `artifacts/startup-load-observer-plan.md:10–25`: upstream non-loading initialization is deferred with native `setTimeout`; candidate non-loading initialization is synchronous during the runtime module evaluation before the browser entry later activates the fixture host.
- In `examples/htmx-v4-host/fixture/trigger-host.lykn`, E4 probes are installed from the `htmx:after:init` handler at lines 554–561 (conditional call at 560). The host's readiness catch-up at lines 380–393 scans already-powered nodes and calls `instrument-trigger-sources`; it does not install E4 probes.
- The served host's corresponding emitted `maybeReady` scan (normal JS lines 425–445) has the same omission. Its E4 install routine is at emitted lines 376–398; the only call is in the after-init listener at emitted lines 635–649. Candidate runtime initialization therefore occurs before that listener can observe `after:init`, and readiness does not recover the missing E4 listeners.

## Minimal prospective correction and limits

If separately authorized, the narrow fixture-only correction is to call the existing idempotent `install-e4-order-probes` during the ready scan when the already-powered node is `e4-owner`. Keep the current `after:init` hook and its idempotency guard. This adds no input, process call, synthetic event, or predicate weakening; preserve all three trusted clicks, the one request, the 15-row/phase assertions, and all other E4 conditions. The current stopped run provides no private-row observation and this receipt authorizes no edit, re-run, source change, or new prompt.

All 14 cases in this candidate ESM mode did not pass: only t01–t11 passed, t12 stopped at this predicate, and t13–t14 were not run. Candidate classic and the remaining required matrix/final gates also remain outstanding.
