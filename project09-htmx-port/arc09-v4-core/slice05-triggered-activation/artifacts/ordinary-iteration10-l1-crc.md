# S05 L1 force-cleanup order CRC

## Pin and evidence boundary

Frozen source commit `bcafed3a4eebf09d6028cc9f1bb522d5510e7337`; host source SHA-256 `739d0df495cc3212f089665585204174953418b7c8a726d4720370aa484a128c`; normal emitted host SHA-256 `9ff7ce29c74078937a9edb56583c01fb88d567ac42d862380e25af6fea81b603`. Pinned upstream `src/htmx.js` is commit `b3ad39a947fe6ee48dd5e9958959e24964dac430`, SHA-256 `479f2bebbfaae2d6c20579b21adc38fdfcd21215842fa4faa78180764265095b`.

The native observations below are from the root04 primary `/private/tmp/lykn-p09-s05-ordinary-run04.iI7zX53c/upstream-esm/root-native-stop.md`, SHA-256 `fd06feed41d58cf0be8471aa4e63998c3f1cff29e24291fe81cb2d1411e32add`. They are root-reported browser evidence, kept distinct from this static source inspection: after W01 parser and W02 E6 passed, one trusted W03 `l1-run` click reached force cleanup, then the host failed before the L1 positive request or Validate. At the probe's actual `after:cleanup` callback the browser trace records `_htmx` present, `statePresent=false`, and `data-htmx-powered` absent. The run stopped with failure retirement; no L1 positive control, Validate, later case, or later mode occurred.

## Source order and incorrect oracle

Pinned upstream `src/htmx.js:935–943` calls `__cleanup(root, true)` before testing whether the root is ignored. In `__cleanup` at `:1007–1024`, each powered element runs `before:cleanup`, listener/timer cleanup, `removeAttribute('data-htmx-powered')` at `:1021`, then `htmx:after:cleanup` at `:1022`; only after those listeners return does force delete `e._htmx` at `:1023`. Thus the correct snapshot during the actual `after:cleanup` callback is marker absent and `_htmx` still present. After `htmx.process(probe, true)` returns, `_htmx` and the powered marker are absent. The runtime candidate has the same ordering at `lib/htmx/v4-runtime.lykn:739–759` (CDC source inspection); this stopped run did not exercise candidate mode.

The fixture records the event-time values in `trigger-host.lykn:594–600` and emitted `trigger-host.js:682–686`. Both checks demand the marker be present at the event-time snapshot: the immediate predicate at source `:1433–1437` and emitted `:1467–1469`, and the finalizer predicate at source `:964–965` and emitted `:1008`. This conflicts with the pinned cleanup order and explains the actual W03 failure. The immediate post-return checks that `_htmx` and the marker are absent and that before/after-process counts did not change are consistent with `process` cleaning before the ignored-root return.

The recorded `statePresent=false` is an observation only. The pinned cleanup routine does not delete `_htmx_state`, but the fixture does not require that field for this L1 oracle; do not add a state-presence requirement. Preserve the distinction between the event-time raw `_htmx` value (`true`) and the post-return raw property (`false`).

## Minimal prospective oracle correction

At both L1 marker predicates, require the captured `poweredMarker` to be false. Continue requiring event-time `rawPropPresent` true, then post-return `_htmx` absent, marker absent, and no process-event delta. Leave `statePresent` as recorded context, not a pass condition. This is a source-supported proposed correction only; no source change, rerun, or acceptance follows.
