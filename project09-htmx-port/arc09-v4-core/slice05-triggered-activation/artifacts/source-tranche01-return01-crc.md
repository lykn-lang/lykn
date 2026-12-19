# S05 source tranche 01: consolidated review return 01

## Confirmed source mismatch

The frozen candidate suppresses an upstream-visible `load changed` failure when the event has no target. This is a source-contract mismatch in the changed trigger path, within the current S05 production ownership.

- Candidate Lykn source: `lib/htmx/v4-runtime.lykn:1116–1128`, source SHA-256 `e81ed18fbc9cbdc2b17afd1ee69e5485b4122f8071eb330bf31448b64e40b1db`. Its changed path requires `(and target ...)` before reading the type/value or calling the WeakMap.
- Candidate normal emission: `target/lykn/build/htmx/v4-runtime.js:1327–1343`, SHA-256 `f12a63317fcc38cec2eddd5c3ac3f75dc844a9a9a977f62ca2cbb8e085f118b0`. The emitted predicate includes `target &&`, so this is not only a surface/emitter ambiguity.
- Pinned upstream: `/private/tmp/lykn-p09-v4-plan.O7fjWypm/upstream/src/htmx.js`, commit `b3ad39a947fe6ee48dd5e9958959e24964dac430`, SHA-256 `479f2bebbfaae2d6c20579b21adc38fdfcd21215842fa4faa78180764265095b`; `__onTrigger` inner at `:758–770`, direct load call at `:851–854`.

Upstream checks `target?.type` for the checkbox/radio exclusions. Null therefore has an undefined type and follows the value branch; it derives `target?.value` as undefined and then calls `values.has(target)`/`values.set(target, value)`. `WeakMap.has(null)` returns false, and `WeakMap.set(null, undefined)` throws native `TypeError`. Upstream’s `load` path calls the guarded handler synchronously with `new CustomEvent('load')`, whose `target` and `currentTarget` are null. With `changed`, the exception is raised before the registered handler is invoked.

In the candidate, the `target` truthiness guard skips WeakMap access. The execution proceeds to `handler(event)`. When this is triggered while `process-element` initializes an actual connected action with `hx-trigger="load changed"`, the upstream TypeError occurs synchronously inside `initializeTriggers`/`__initializeElement`; it escapes `process` before `htmx:after:init` and before any request handler or HTTP request. The candidate instead can continue through the actual handler and initiate the request. Candidate call sites are `v4-runtime.lykn:1205–1207` and `:1295–1308`; emitted process path is `v4-runtime.js:1544–1559`. There is no surrounding catch on initialization.

## Minimum correction and native discriminator

Preserve the pinned sequence and its native failure: derive an optional target type, perform the checkbox/radio comparison without guarding target truthiness, derive optional target value, and pass the original target/value to the actual WeakMap `has`/`get`/`set` operations. Do not replace the null key or synthesize a type error.

The minimal native oracle is a real connected action subtree with `hx-trigger="load changed"`, inserted into the actual fixture document and passed through actual `process` inside a fixture-side `try/catch`. Record the caught native error’s constructor/name and assert no app HTTP arrival and no `htmx:after:init` for that element. In the same real mode, include a distinct plain `load` action that successfully completes initialization/request handling; this proves the failed changed case did not merely suppress all load triggers. Keep the upstream and candidate observations tied to exact served source/emission hashes. No fake DOM, mock event or alternate implementation is evidence.

## Narrow adjacent check and limits

I checked the adjacent target/value accesses in this same `inner`/`guarded` path. No other confirmed null-target optional-access mismatch was found: candidate `target` dereferences in the changed branch are behind the target guard, and candidate `target`/`matches` checks in the target filter return on null, matching upstream’s optional match rejection. This finding is limited to changed-value semantics for a targetless `load` event.

This is a no-fix source review. I changed no source, fixture, generated output, planning file or test, and ran no test, build, server or browser. It is one consolidated source return, not acceptance of any RF row. The previous no-blocker receipt remains historical as issued: `/private/tmp/source-tranche01-crc.md`, SHA-256 `61f6dfb06e2016a2007948e957688ddd39a78a2eeb828894d8f83a126ef51e03`.
