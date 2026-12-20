# Iteration 18 narrow source-contract addendum

This addendum supplements, and does not replace, the independent review at
`/private/tmp/s05-timed18-source-readiness-crc.md` (SHA-256
`9d76eb72456696098c48ff080f9475db01528a1b89c1edea1836aa31c7b2b3b2`).
The reviewed source remains commit `256e3599672d53e5084a5dfca39818e5f193ebc4`,
tree `a2b4482888df9a32945ddbe9b8a3d4d91166311e`, clean, with the timed-host
source SHA-256 `795ba89271abf3ded66361b33d384d97d6525b31be1be0676b41dc1e3439cebd`
and its normal emission SHA-256
`ab29763103df9c40b523b08afa969521be2db73a5d54c3985c2fc544efb4f92c`.
The pinned upstream source is `src/htmx.js` at SHA-256
`479f2bebbfaae2d6c20579b21adc38fdfcd21215842fa4faa78180764265095b` in the
detached b3ad39a947fe6ee48dd5e9958959e24964dac430 tree.

## Confirmed init API predicate mismatch

Pinned upstream `src/htmx.js:155-176` creates `#internalAPI` with HCON,
attribute and request helpers, `onTrigger`, and related internals; it has no
`process` or public `trigger` property. At `src/htmx.js:230-234`,
`registerExtension` calls `extension.init(this.#internalAPI)`. The public
`htmx` object is the separate Htmx instance returned from the module.

The Lykn runtime has the same distinct objects: `lib/htmx/v4-runtime.lykn:1390-1396`
constructs `internal-api` from HCON, attributeValue, htmxProp, triggerHtmxEvent,
parseTriggerSpecs, and onTrigger; `:1397-1405` separately constructs and exports
public `htmx`, including `process` and `trigger`. `register-extension` at
`:224-236` passes `internal-api` to `extension:init`.

The timed host records `sameHtmx`, `hasProcess`, and `hasTrigger` directly from
the `actual-api` parameter (`trigger-timed-host.lykn:1241-1245`; emitted
`trigger-timed-host.js:1267`). Those are respectively false, false, and false
for the correctly supplied internal API. `finish-case` then requires all three
truthy (`trigger-timed-host.lykn:1127-1133`; emitted host around `:1075-1079`).
That assertion deterministically rejects a conforming init callback in every
mode/case; no native execution is needed to establish this source-contract
contradiction.

Minimum prospective host-only correction: assert the one real init invocation
and its mode/registration, identify its internal API as distinct from public
`htmx`, and verify internal members that the actual runtime contract supplies
(for example callable `parseTriggerSpecs` and `onTrigger`). Check public
`htmx.process` and `htmx.trigger` separately on the selected public object.
Do not require all internal API fields to equal the public API or invent a
15-field parity contract. No source change or new native stimulus was made.

## Confirmed failure-teardown hx-on load reinitialization

`fail-case` marks failure and disables the controls, removes only descendant
`hx-trigger` attributes, then calls `(state:htmx:process root true)`
(`trigger-timed-host.lykn:1144-1161`; normal emission around `:1288-1304`).
It does not remove the `hx-on` declaration. The timed fixture retains
`tt-load-statement` with `hx-on="load -> ..."`
(`trigger-timed-index.html:143`).

In the pinned upstream, `process(root, true)` force-cleans and then processes
hx-on attributes (`src/htmx.js:934-952`). The hx-on handler is installed from
the retained attribute (`src/htmx.js:1724 onward`). During trigger setup, a
`load` event name invokes `spec.handler(new CustomEvent('load'))` immediately
(`src/htmx.js:848-854`), rather than waiting for an external load dispatch.
The Lykn runtime has the matching order: `process` force-cleans then calls
`handle-hx-on-attributes` (`lib/htmx/v4-runtime.lykn:1312-1333`), and
`on-trigger` immediately calls the guarded handler for `load` (around
`:1160-1180`). Thus failure cleanup can re-run the fixture's authored startup
guest and dispatch another `tt-load-diagnostic` after terminal failure. The
`hx-trigger` removal prevents the startup request elements from being
reinitialized through those declarations; this finding concerns the retained
hx-on guest side effect, not an inferred additional HTTP request.

Minimum prospective teardown correction: before forced reprocessing, neutralize
the owned startup `hx-on="load ..."` declaration (or narrowly exclude that
fixture guest from this failure reprocess), while retaining the real cleanup
and failure-retirement proof. Do not remove or weaken the normal startup-load
case. This is a source-derived teardown effect; no native failure/cleanup action
was run in this review.

## Boundary

These are additional deterministic source-contract blockers to the existing
iteration 18 terminal-continuation findings. They do not change the retained
backend protocol evidence or imply any native timed-row result. No files in the
source tree, generated output, browser, or server were changed or exercised.
