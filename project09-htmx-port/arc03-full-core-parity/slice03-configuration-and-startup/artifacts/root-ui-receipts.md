# Independent configuration and startup receipts

2026-12-14. Browser comparisons use only the actual ChatGPT in-app browser, a
Lykn loopback fixture and the actual package artifacts. Upstream htmx 2.0.11
comes from git commit `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`, minified
asset SHA-256 `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`.

## Provisional engineering gate and generated metadata defect

On exact `1c6fd5e8a9b86c9b2eb4c81cea4a3aa63b5c7bdb`, independent canonical
`make check` in a clean, disposable checkout exited 0 with 1,662 tests,
76 steps, 482 documentation tests, and build/lint. Checkout was clean.
Log `/private/tmp/lykn-p09-a03-gate.ssmkTR/s03-1c6fd5e8-preliminary-make-check.log`.
This snapshot fails the browser metadata requirement.. Inspection of the
generated runtime corroborated the independent reviewer: the truthy
`<meta>` element path calls `JSON.parse(element.content)` in a try
statement, discards its value, then executes bare `return;`. The separate
metadata merger does contain valid assignments, but receives a falsy value
even for populated valid metadata and never executes them. No browser pass
or malformed-metadata parity is recorded against this provisional snapshot.

## Repaired truthy metadata, shallow replacement and outer swap

Exact source `da7f4c32306a099b8d60d873067401e994f98015`, generated runtime
SHA-256 `d849eb581378f7d4f1c7e77d9ba10f143c72ae2d76db0e83372116a587ac806d`
and mod `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`.
Owned CC fixture had HTTP-ready served assets, initially zero counts in both
modes. One native BUTTON click per mode after Ready. The two independent HTTP
receipts agree with the browser. Each recorded one GET with HX-Request true,
HX-Trigger `run-response`, HX-Target `swap-target` and no request body.

Observed in pinned upstream and packaged ESM:

- Pre-click DOM had one `swap-target` with text `initial-target`. After the GET
  the new node had text `updated-meta-outer`. The fixture retained the
  exact original node and directly found replacement identity changed.
- Configuration was initially plain with default `innerHTML`. The merged
  object is different and plain, with `outerHTML` from the first metadata
  element and unknown enumerable value 17. The old object's `innerHTML`
  survived and the nested attributes array remains the same reference.
- Exactly one stylesheet contains the expected custom indicator/request
  selectors and has the `arc03-nonce` nonce. The fixture inspected native
  nonce property, while browser read-only element access also exposed CSS.
- Named ESM config points to canonical htmx.config both before and after its
  replacement.

This packet covers only the truthy/first metadata case and the resulting
outer swap and stylesheet. The following packets cover additional metadata
inputs, live external replacement, and the entrypoint and handler checks.

Independent canonical `make check` at exact `da7f4c32` exited 0 with 1,662
passed and 76 steps, plus 482 documentation tests. Tracked checkout was clean.
Log `/private/tmp/lykn-p09-a03-gate.ssmkTR/s03-da7f4c32-preliminary-make-check.log`.
Distinct independent package verification reproduced runtime SHA above and
genuine IIFE SHA-256
`ec9a666318c67f135f1be73d68307849ad43e40156f441c670529607f5d003c7`.
That exact IIFE was built, while this specific browser comparison used ESM.

## External replacement after a request, and an ESM import after window load

Exact fixture source `4460a978b7eb1d472d041ef0f451706410ddbcaa`.
Packaged runtime remains `d849eb58…` with no product change. CC pinned
served observer `8e33ade8…`, ESM driver `478e9a69…` and the reused
late driver `2faa5482…`. Five native actions and five independent actual HTTP
receipts, all 1 GET on their distinct initially empty keys.

In both classic upstream and packaged ESM, the action `run-response` sent
the first bodyless GET with HX-Target `swap-target`. The existing target
retained identity and displayed `first-response` from its inner swap. After
the first settle, the driver replaced the actual public `htmx.config` object
and exposed a second native control. `second-response` sent a separate
bodyless GET with the same target ID. Under the new default `outerHTML`,
the browser verified a different target node with text
`updated-external-second`. The Lykn-only named config stayed on the prior
object after this external assignment, and upstream reported no named
binding. Internal metadata replacement has a separate positive named ESM
identity witness above.

The `late` mode reused the established post-window-load dynamic import
driver. Browser receipt shows `DOMContentLoaded` at interactive, then
window load at complete, then a BODY instance of `htmx:load` at complete.
The fixture reports that it loaded the packaged module and that the document
was complete. A subsequent native click produced exactly one GET targeting
`run-response`, and the response marker yielded a separate load event.

## Metadata edge values and styles

Exact fixture source `5866839126135d470eb7da63a608130cbf332055`, same runtime,
mod and genuine classic bundle bytes as above. This packet used upstream and
ESM. I confirmed 16 fresh zero counters before 16 native clicks, then
independent direct reads of exactly one bodyless GET per key. All HX-Target
values were `swap-target`, HX-Trigger `run-response` and HX-Request true.
Every case retained the original target node after an innerHTML swap.

| Configured input | Config identity | Actual style observed in both modes |
| --- | --- | --- |
| JSON `0`, `false`, `null` | Same | One default indicator style, no nonce. |
| Malformed JSON | Same | One default indicator style, no nonce. |
| JSON `{}` | Replaced | One default indicator style, no nonce. |
| `includeIndicatorStyles: 0` | Replaced | One default indicator style, no nonce. |
| `includeIndicatorStyles: false` | Replaced | Zero styles. |
| Custom indicator/request classes with nonce | Replaced | One custom indicator style, nonce `arc03-nonce`. |

Each configuration remains plain, old config default remains innerHTML and
the nested array is shared across the observed initial active configuration.
ESM named config matched each bootstrap outcome. Malformed JSON logged one
`SyntaxError` from the matching upstream runtime and one from the matching
packaged runtime, with matching parser text. Browser developer logs also
retained the earlier upstream entry when the ESM page was opened, so these
two distinct outcomes are attributed by asset URL. Both completed their
requests, with zero eval-denial events.

## Absent metadata, shared browser entrypoints and declarative request handlers

Exact fixture source `d257c9e0a4b12be56a62ee17397d560ed918018a`, unchanged
packaged runtime and classic bundle. CC pinned compiled observer
`3c71a61e4db47c0c1bb20e641322d1a2745d029a960fe0fc26fffdddbc7a130e`,
dual-entry driver
`9300cb91b6d1703c1b5ec55834cf45f0804ae497d479f7abaf23c347b71be750` and server
`59d4806dde1ff0121f3343faed05e1c0a0957befd34a9d56804e6a8231b0a7ec`.
I confirmed all 27 HTTP keys started at zero before 31 native clicks. Their
final direct counts were 25 keys with one real request each and two
cancellation keys at zero, consistent with the browser. The four two-action
keys each used one request to swap and then one native click on the inserted
handler control.

- `meta-absent`, upstream and ESM: canonical config and target node retain
  identity, innerHTML default, one indicator stylesheet and one BODY load.
- `dual/meta-truthy`: the same staged runtime module is consumed by actual
  mod and browser ESM. All 14 separately projected API-object and config
  reference comparisons match before and after metadata processing across
  mod, browser, global and the named config binding. Both readiness captures
  say interactive, one BODY load fires, config identity changes, and the one
  actual GET replaces the target node. Dual driver's before/after swap style
  labels differed from the observer field names and read back null. The
  browser independently confirmed identity and swap replacement. The root-only
  absence of a global remained pending for this snapshot.
- `wildcard-parameter`, `wildcard-htmx-dash`, `wildcard-double-colon`,
  `wildcard-double-dash`, `wildcard-data`: each spelling has its own
  request-origin BUTTON. All ten actual POSTs carry exactly `foo=bar` and
  the same body is swapped back into the browser. Each case has one POST
  with HX-Target `swap-target` in upstream and ESM.
- `wildcard-cancel`: both native clicks leave the original target text
  unchanged and the receiver empty. The observable is cancellation via the
  bound attribute. The event flag remained unmeasured.
- `wildcard-this`: each handler's retained `this` equals the actual action
  button. `wildcard-multiline`: projected object contains `foo=true`
  and `bar=false`. `wildcard-multiple`: the same parsed multiline values
  appear and separate after-request handler sets `foo=true`. Each consumed
  one bodyless GET with matching target in upstream and ESM.
- `eval-disabled`: each native click produces exactly one actual
  `htmx:evalDisallowedError`. The author handler's `foo` value remains
  absent and the ordinary GET succeeds.
- `wildcard-innerHTML` interim case: clicked inserted `#bar` after the
  one matched GET. The strict bar value and original foo handler remained
  pending in this snapshot. In the interim `wildcard-cleanup` case, each
  actual swap inserted a new `#foo` whose click incremented `tempCount` to 1.
  owned handler and a second replacement require separate evidence.
- `wildcard-dash` was held before clicking. Its fixture had no expected
  completion transition for a request-free handler.

## Handler lifecycle and disabled-control attempt

Exact source `74ab0828c58e6b0feb7678bb743fc5941559c501`, unchanged package
bytes. Served observer SHA-256
`037ceb714457b57be621c38b2010784ea8ef67acd5385e0a162f4eec637fde73`; server
`b09593f66f11cf3fc3bc121bedf82b221a5e9f25a80f6a895aec1bb07da59caa`.
All 21 HTTP keys began empty and were independently read again after 35 native
clicks. Thirteen mode runs produced complete browser receipts.

- In `click-only` and `wildcard-dash`, each upstream and ESM handler sets the
  expected strict boolean and sends zero requests.
- In each `wildcard-innerHTML` run, clicked old `#foo`, swapped via one real
  GET, then clicked inserted `#bar`. `foo=true` and `bar=true` were both
  projected and actual beforeCleanup event recorded `foo`.
- In each `wildcard-cleanup` run, two separately observed GETs swapped the
  fixture region. Each inserted `#foo` was clicked once. Final count was
  2 from two clicks, with two actual beforeCleanup events for old `foo`
  nodes. Retained detached-reference dispatch is a distinct pending witness.
- In native open-shadow runs, upstream, actual ESM, and the genuine classic
  bundle each process a real shadow root. Native shadow button click sets
  `foo=true`, sends one actual GET to HX-Target `shadow-button`, and
  updates the still-connected shadow node with `updated-response`.
- Root ESM `meta-absent` directly reports `window.htmx` absent before and
  after startup. Config and target identity are retained and one GET
  completes. In corrected `dual/meta-truthy`, all 14 API/config comparisons
  are true, old default remains `innerHTML`, active becomes `outerHTML`,
  and both ready-state captures are interactive. The one request replaces
  the target node.
- Eight security attempts issued the intended native inputs, four single
  clicks on static own/ancestor cases and four two-click dynamic cases.
  Receiver records show zero GET on each static key and one total per
  dynamic key, with the first response visible before dynamic disable.
  Observer never produced a final receipt in either runtime. Inspection
  of the generated fixture confirmed it omitted both security click
  branches: a missing close after the cleanup branch gave the outer
  conditional extra forms and only the next conditional reached JS as its
  alternative. This is an incomplete negative-body witness, pending
  corrected precise replay. No browser result is claimed for that shadowed
  observer code.

## Repaired guard receipts, stable reprocessing, and actual detached listeners

Exact source `8fbb9b4e8217bed3c930ed03bc80e8aadc8c4d29`, unchanged
packaged runtime, mod and true classic bundle. CC verified served observer
`2caf17f52b6dfc603c499721b17fff1768fa4ccd818cdf896a782f74171f8ddc`,
ESM driver `4efebf7f3bff3c659f231b3523283f4666a0e9f5ad422449aeab43be97a8e8d5`,
global driver `ac517773612328afedce7e80df1b6de2c3f8901599978fa5e5eabea60107577a`,
and server `e94b6837a72e8877ec156dace03d3b6be5fa5ec43761ece03c3c3d27877cc487`.
I verified all 17 request counter keys initially zero, then observed
25 native clicks, four programmatic retained-element clicks, four
programmatic CustomEvent dispatches, and 17 independent final HTTP reads.

| Repaired or supplemental case | Observed in the in-app browser and receiver |
| --- | --- |
| Static own/ancestor disable, upstream and ESM | Four native clicks, zero GET on every key, `foo` remains absent. Each previously missing receipt completes. |
| Dynamic own/ancestor disable, upstream and ESM | Two native clicks per mode/case. Between clicks, first response is visible and the actual correct button or ancestor has `hx-disable`. Final receipt records both inputs with one GET and aggregate `tempCount=1`. |
| Stable reprocess, upstream and ESM | Fixture calls actual `htmx.process` twice on unchanged action before one native click. Real receiver shows one GET and only one increment (`tempCount=1`). |
| Custom events, upstream and ESM | Immediately after startup, the Lykn driver dispatches an actual pair of DOM CustomEvents. Both event names are observed once, `foo=1` and `bar=1`, and receiver stays at zero. The public `htmx.trigger` API is tracked in Slice 09. |
| Handler cleanup, upstream and ESM | Two actual replacement GETs and two newly inserted native action clicks. Final handler count 2. For each removed Element, fixture observed `isConnected=false` then performed its real programmatic `.click()` and observed unchanged count. Both detached probes pass in both modes. |
| Shadow button, upstream, ESM and genuine classic | Each native open-root action sets `foo=true`, sends one GET to `shadow-button`, and updates target text to `updated-response`. |

The previously missing guard outcomes have their own fresh successful replay.
The earlier observer failure remains preserved with its exact source.

On exact `8fbb9b4e`, the independent disposable checkout was clean and began
without `target/lykn/dist`. Standalone `make test-suite` passed 1,662 tests,
76 steps and zero failures. Canonical `make check` passed the same suite
plus 482 documentation tests, and completed build and lint. Both exited 0
and the tracked checkout stayed clean. Logs
`/private/tmp/lykn-p09-a03-gate.ssmkTR/s03-8fbb9b4e-no-dist-test-suite.log`
and `/private/tmp/lykn-p09-a03-gate.ssmkTR/s03-8fbb9b4e-make-check.log`.

## Strengthened fragment setup and an invalid browser driver

Exact `85e20574972e7f1bcb5101f1ec79b290cc6f2a1a` passed standalone no-dist
suite (1,662 tests, 76 steps) and canonical check (same suite plus 482
documentation tests); both exited 0, exact checkout clean. No browser
native attempt is credited to this source. CDC caught that its fragment was
installed before the initial BODY scan, allowing normal startup to attach
the handler even if detached fragment processing failed. The next fixture
moves its installation to BODY `htmx:load`.

Exact successor `b2e06708eea74baabebe04f348ba73b676f4e2d2` was preflighted
at loopback port 8118, with all six relevant counters initially zero. The
separate port preserved another existing listener. In the in-app browser,
both fixture driver modules logged `SyntaxError: Identifier 'driver' has
already been declared`. I fetched the exact served driver and confirmed two
`const driver` declarations in one dynamic afterOnLoad block at lines 66
and 74 of the ESM module. The same source duplication exists in the global
driver. The fragment button never appeared in either mode, so no fragment
click or GET occurred. Each of the four dynamic routes received its first
native click and one real GET, corroborated independently. The driver
failure prevented the disabled-ready transition, and no second click
occurred. Runtime bytes remained the same, and the earlier complete guard
pass remains attributable to `8fbb9b4e`.

On exact `b2e06708`, standalone `make test-suite` started from absent dist and
exited 0, 1,662 tests and 76 steps. Canonical `make check` exited 0 with the
same suite plus 482 docs, tracked checkout clean. These green engineering
gates did not exercise the invalid fixture driver in a real browser.
Logs `/private/tmp/lykn-p09-a03-gate.ssmkTR/s03-b2e06708-no-dist-test-suite.log`
and `/private/tmp/lykn-p09-a03-gate.ssmkTR/s03-b2e06708-make-check.log`.

## Final fragment and dynamic-disable comparisons

Exact `57b91ad06525380c4a8bb2a841a5bc4360663f16`, fixture-only repair
reusing the dynamic driver binding. Packaged runtime still has SHA-256
`d849eb581378f7d4f1c7e77d9ba10f143c72ae2d76db0e83372116a587ac806d`.
CC preflighted the corrected served server `c96379ef…`, observer
`74e81229…`, ESM driver `b55de71b…`, global driver `c5b949e6…`,
and six zero request counters on port 8118.

In the upstream and actual ESM fragment routes, the Lykn fixture begins
after the normal BODY startup scan. The actual condition is nodeType 11,
one process event before append and a disconnected node before insertion.
After append, the actual action is connected under `fragment-host`.
A native click sets `foo=true`, updates its text to `updated-response`
and produces one GET with HX-Target `run-response` in each mode.

For dynamic own and ancestor disable in both modes, the first click increments
the handler to 1, reflected by the fixture immediately before dynamic disabling.
The responsible owner has its actual `hx-disable` attribute when checked before
the second native click. The final counter is still 1 with two native click
receptions, and the receiver records exactly one GET targeting `swap-target`.
Ten native clicks and six independent actual receiver reads completed this
packet. Total across exact snapshots is 128 native clicks, eight separately
labeled programmatic DOM actions and 100 final receiver-key reads.

## Exact final engineering gates

The independent disposable checkout was clean at detached
`57b91ad06525380c4a8bb2a841a5bc4360663f16`. I moved out its prior generated
dist and confirmed `target/lykn/dist` absent before standalone
`make test-suite`. Exit 0 with 1,662 tests, 76 steps and zero failures.
Canonical `make check` exited 0 on the same commit with the same test suite
and 482 documentation tests, plus the repository's normal build and lint
checks. Tracked status stayed clean. Logs
`/private/tmp/lykn-p09-a03-gate.ssmkTR/s03-57b91ad0-no-dist-test-suite.log`
and `/private/tmp/lykn-p09-a03-gate.ssmkTR/s03-57b91ad0-make-check.log`.
