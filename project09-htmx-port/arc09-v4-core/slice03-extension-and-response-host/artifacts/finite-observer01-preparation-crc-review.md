# Finite observer freeze CRC review

Date: 2026-12-18

## Exact reviewed snapshot

This is a partial finite-observer draft, not a complete browser-ready packet.

| File | SHA-256 |
| --- | --- |
| `/private/tmp/lykn-p09-s03-cc/freeze-finite01/source/fixture/activate-host.lykn` | `ec2d7eb55f940034428965d8b010964e5e7764350e91afb195db08f00a4eb5d7` |
| `/private/tmp/lykn-p09-s03-cc/freeze-finite01/emitted/activate-host.js` | `eb9103743fb8c3f0de31de3d058430398d1928fac0301f7b6af0f1a9a78866bf` |
| `/private/tmp/lykn-p09-s03-cc/freeze-finite01/source/fixture/upstream-esm-entry.lykn` | `f32c14c94d39dd6ac4f24e135f16eff870a0487d5c7c88555e3b4562e5d9a696` |
| `/private/tmp/lykn-p09-s03-cc/freeze-finite01/emitted/upstream-esm-entry.js` | `9bd1c06067d99716a698eead05fb994316712b3d6a1bdd70da8384851ec132c6` |
| `/private/tmp/lykn-p09-s03-cc/freeze-finite01/source/fixture/classic-entry.lykn` | `4e6d0d7463d205ce2c969a134becaa4006fee0f9743e8201fab2086e4b80394d` |
| `/private/tmp/lykn-p09-s03-cc/freeze-finite01/emitted/classic-entry.js` | `4a8dab91cae1fb4369221e2d94850e5627e8c6d3aad708b26c7f7ec5f54e4469` |
| `/private/tmp/lykn-p09-s03-cc/freeze-finite01/source/fixture/index.html` | `fe9bfd39eb341d392491db5b45910cd3b9dbc4b77a7d2009cb25ed991ae5f824` |
| `/private/tmp/lykn-p09-s03-cc/freeze-finite01/source/main.lykn` | `67b36a0bc16e37ade8bb4738a204aa128816b40f4b927fd5fc73bb488c94a5a2` |
| `/private/tmp/lykn-p09-s03-cc/freeze-finite01/emitted/main.js` | `e4eedb07c8a5678418195e3f7bc0013f59cd7ca20d9f563fee78841d369cbdcd` |
| `/private/tmp/lykn-p09-s03-cc/freeze-finite01/source/protocol-check.lykn` | `2a0140207df08009048c31e73d9563aca16596983f199d823bb48be24548e8aa` |
| `/private/tmp/lykn-p09-s03-cc/freeze-finite01/emitted/protocol-check.js` | `f483666bb8fcbfcdbeea110b77708bafc474b34eb380692fe143d8aa14da9d79` |

The source snapshot has no `candidate-esm-entry.lykn`, and no corresponding emitted `candidate-esm-entry.js` is in the frozen emission directory, although the frozen server route and HTML select `/assets/candidate-entry.js` for `candidate-esm`.

## Findings against this exact snapshot

1. **The upstream classic mode selects an ESM entry.** Frozen `/private/tmp/lykn-p09-s03-cc/freeze-finite01/source/main.lykn` selects the core script and entry path. For `upstream-classic`, it serves a classic `<script src="/upstream/htmx.js">`, but selects `/assets/upstream-entry.js` for both upstream modes. That entry statically imports `/upstream/htmx.esm.js` and calls the host with hard-coded mode `upstream-esm`. The classic comparison therefore loads two runtime forms and does not measure classic startup. Route upstream-classic through the classic entry.
2. **HTML token substitution is first-occurrence only.** The frozen server calls `page:replace` once for `__MODE__` and once for `__RUN_ID__`; both tokens occur multiple times in `index.html`. Remaining occurrences survive, including the form URL's run ID, so the intended browser POST can reach the server with a literal placeholder. Use a source-supported all-occurrences replacement and verify each rendered token. This is a distinct blocker from mode-to-entry selection.
3. **Upstream ESM global assignment is masked.** The frozen upstream ESM entry explicitly assigns `globalThis.htmx = upstreamHtmx` before activation. The pinned original `/dist/htmx.esm.js` already assigns `window.htmx = htmx` and exports the default object. The assignment hides whether the selected real ESM module established the expected global. Assert the natural global identity before host activation, or remove the redundant assignment; candidate-specific setup can remain explicit where needed.
4. **No operator-held release/final capture exists.** The observer automatically POSTs ACKs for `first`, `release`, `second`, and `empty`. It records the message before ACKing, but it does not wait for a request-finally/restored receipt before releasing the `release` stage, nor does it hold the final empty/EOF stage for terminal capture. Upstream calls the real `release()` before dispatching `hx:release`; its request-finally continuation should run before the asynchronous ACK fetch is serviced, but this draft does not gate or independently establish that order. It cannot support a claim that final/control restoration was witnessed before the second frame/EOF without an observed hold/receipt.
5. **Cancellation control restoration is not observable.** The frozen cancel controls are buttons without `hx-disable` or `hx-indicator`. The generic `finally-restored` listener records `source.querySelector("button")?.disabled` and the separate `#indicator` class. For these button sources that disabled field is null, and the source button's own `htmx-request` class is not recorded. The hook does record final-event occurrence/count, but the snapshot cannot prove cancellation-specific restoration of a state it does not observe.
6. **Timer evidence is only a handle-presence bit.** `finally-request` records `hasTimeout`, derived from the actual `ctx.requestTimeout` handle. It records no assignment/start time or elapsed interval and no no-abort window. This is not the native elapsed handoff evidence needed to assess the real timeout lifecycle.

## Confirmed repaired item

The previous raw-response identity tautology is repaired in this snapshot. The observer saves the actual `ctx.response.raw` in `responses` during the probe's before-response hook, then compares the later finally hook's `ctx.response.raw` against that saved object. It records `bodyUsed` at both times. The pre-response hook also records actual context identity against the context saved in config-request. These records contain primitives only; raw `Response` and `ctx` objects stay in Maps and are not serialized into the trace.

## Other scope and evidence limits

- Host activation is an exported `activateHost(selectedHtmx, selectedMode)` function with no module-top-level DOM work. Upstream ESM entry imports it and calls only after the htmx module resolves; classic entry calls only after the classic runtime has installed `globalThis.htmx`. This startup structure is sound apart from the two mode/global-identity findings above.
- All HTML controls begin disabled; activation enables them only after the original `hx-sse.js` script loads and `htmx.process(document.body)` completes. The activation trace uses JSON-safe primitive fields and arrays; identity comparisons are reduced to booleans.
- The probe is registered before the vendor script is injected, so its real `htmx_before_response` hook can capture the raw response before original hx-sse returns false. The probe's hook records raw `bodyUsed:false`; the DOM before-response listener and ordinary after-request listener are intentionally expected to be absent after takeover. The later finally observation uses the saved raw object, not an immediate self-comparison.
- The page's run ID is a placeholder substituted by `main.lykn`; `main` defaults to `native` only when the root URL omits `runId`. The backend protocol check separately used `protocol` and `timeout` on a fresh zero-ingress process. Browser request headers, hook order, DOM, timers, and controls remain unproven until a real native-browser run.
- The exact candidate ESM entry, asset read allowlist/route, and whole mode matrix are not present in this frontend snapshot. Backend protocol success does not establish static asset loading or browser module linkage.

## Disposition

No native/browser acceptance was performed in this review. This snapshot needs a consolidated correction for mode selection, all-token substitution, natural upstream ESM identity, an actual held release/final capture, observable cancellation cleanup, timer elapsed evidence, and complete candidate ESM linkage before it can serve as a finite-observer freeze. Findings are scoped to this exact snapshot; later files need independent hash-bound review.
