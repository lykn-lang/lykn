# S05 L1 async guest scope CRC

## Pin and native boundary

Frozen host source commit `4fe7f72e9412716337a6a33fa0595b85c18b2220`; source SHA-256 `a422e4079798e32bcbe4b5ad726e6fa8b0d295a2a966bcd6841cfe59273f26d3`; normal served host SHA-256 `695a320f513d6f20b3146e2ff3bdbc3e8c9f0211c64e37c10ebcac9e0b9fba1a`. Pinned upstream is b3ad39a9 with `src/htmx.js` SHA-256 `479f2bebbfaae2d6c20579b21adc38fdfcd21215842fa4faa78180764265095b`.

The actual x03 browser record is in `/private/tmp/lykn-p09-s05-ordinary-run05.ZeB4mQ82/upstream-esm/root-native-stop.md`, SHA-256 `b64c3b7a1606edc939c19161df1be7919ed48007e92bb1302bc9555c8f321961`. After x01 parser and x02 targetless-load passed, x03's single L1 setup click passed the corrected cleanup probes. The actual async guest dispatch then produced `ReferenceError: elt is not defined`, with one htmx:error console diagnostic. The fixture timed out waiting for its async witness and retired the run as failed. It did not reach L1's positive request, Validate, later row, or another mode. This is an upstream ESM fixture failure, not evidence of a candidate-runtime result.

## Pinned guest scope and fixture expression

The real fixture expression is `trigger-host.lykn:1463` (normal output `trigger-host.js:1480`):

`await Promise.resolve(); globalThis.__triggerL1AsyncResult = { sameThis: this === elt, eventType: event.type, detailValue: value }`

Pinned `__executeJavaScript` at `src/htmx.js:911–925` constructs a dynamic Function/AsyncFunction from the actual API methods, extension-provided scope, and the supplied object, then invokes it with `thisArg` as `this`. For hx-on, `__handleHxOnAttributes` at `:1728–1734` supplies only `{ event: evt }`, wraps the guest body with `with(event?.detail||{})`, and catches/report errors as `htmx:error`. The fixture has no `htmx:scope` extension providing an `elt` alias. Thus `this` is bound to the node carrying the hx-on attribute; `event` is the actual dispatched CustomEvent; and `value` is resolved from that event's actual detail object. `elt` is an unbound identifier and raises before the object literal can record `sameThis`, event type, or detail value.

Sibling statements in the same L1 markup use valid supplied bindings: the direct `hx-on@@after@init` guest and descendant `hx-on="htmx@after@init …"` read the provided `event.target`; the actual click guest uses an explicit `globalThis` counter; the error and symbol guests throw explicit global values. None establishes an `elt` binding for the separate async guest.

## Minimal prospective correction

Use `this === event.target` in that one async guest identity comparison. The event is dispatched directly on the same connected node whose hx-on handler is being called, and `this` is the element `thisArg`; the event retains its target after dispatch. This preserves an actual `this`-to-event-target identity check together with the existing event-type and detail-value checks after `await`. No alias, helper, API, synthetic substitute, or new stimulus is needed. This is a source-supported proposal only; no patch or replay occurred.
