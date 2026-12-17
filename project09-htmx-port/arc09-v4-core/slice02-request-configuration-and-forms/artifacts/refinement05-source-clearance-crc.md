# Independent amendment03 clearance — 2026-12-17

Exact freeze: `/private/tmp/lykn-p09-s02-r05-amendment-static-review-03`.

- External 23-file inventory SHA-256 `b01949d35ee9709136f275665dfeb205b0d653898f05f4943a939e2ca095ed16` matched; all entries verified.
- Runtime Lykn / emitted JS SHA-256: `4fd7ca1ee0b545b0a535404a19329870c4095c7bbe231009406cd9a8b7202845` / `207a1b4971b3712e26f623d7fbe27be8ef152b4c785a64bb639111092d8de236`.
- Observer Lykn / emitted JS SHA-256: `2b51f13ebe28c8c0cdc5eddc27457576a61f69f3001760368bc1939296e313a5` / `1efd31075911fefc251b570748e9d69c73784e50ae0438b85d0572a776b38ddc`.
- The four HCON falsey checks bind `Object.keys(...)` results and assert numeric `.length === 0`. Runtime dispatch adjusts lifecycle names using the configured meta character while retaining prior recipient, detail, bubbling, cancelability, composed, and dispatch-result behavior.
- Correction to the prior amendment02 finding: `ref-snapshot(name,event-name,event)` now uses the canonical listener name for lifecycle `eventType` and phase semantics, records actual `event.type` as `wireEventType`, and retains native `sourceEventType` from `ctx.sourceEvent`. Its sole caller passes `(source-id,event-name,event)`. Existing phase and witness assertions remain unchanged.

Inventory and exact frozen bytes independently inspected. Author logs show focused check/lint/compile/kernel/parser success; no rerun, browser/native result, full-gate result, or slice acceptance is claimed. Cleared for the authorized source commit/full gate/affected staging, with native/browser and RF acceptance still pending.
