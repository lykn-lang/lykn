# Independent ordinary trigger receipts

The product under test is Project09 Arc03 Slice04 in the assigned source
worktree, using the pinned htmx 2.0.11 baseline
`fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`. All browser actions here use the
actual ChatGPT in-app browser and a local Lykn HTTP fixture.

## Preliminary engineering check

Exact runtime-only commit `c0c16b972f6974e1f0d617e5871e9f9f500f9d15` and its
`lib/htmx/runtime.lykn` SHA-256
`a0a3d7380c1ad4be7ee5508af26621cb8024456689fc960753424321723bb391`.
Clean detached checkout in the independent disposable clone. Canonical
`make check` exited 0 with 1,662 tests, 76 steps, 482 documentation tests
and the normal build/lint checks. Tracked status stayed clean. Log
`/private/tmp/lykn-p09-a03-gate.ssmkTR/s04-c0c16b97-preliminary-make-check.log`.

This engineering checkpoint precedes the first fixture source and browser
acceptance. During mutable development, generated code inspection identified
incorrect helper nesting and a cache hit writing to an array's `value`
property. Those source structures were corrected before the committed
checkpoint. The initial failing draft is a separate, attributed development
observation, with no claim about an immutable pre-fix build.

The runtime checkpoint's direct compiled JavaScript SHA-256 was
`0e1386f006fa520977623a53396dd760c92f50451250dab1a8f8b3d6d874b0df`.
The corresponding browser bundle build yielded
`f0a0439fc7c02741f86e5044a62ed585c48afb24529fa1f9c0ec4484450c2667`.
Its normal compilation and Make results preceded independent source review.
That review held the ordinary-action cancellation and empty-trigger activation
assertions for correction in S04 iteration01. It also caught a preview
attempt that would serve raw ESM as a classic script. The preview was
withdrawn before any root browser action.

## First preview held at the source review

Exact `20bd42045ddb818c33349a7d6105b607eaa2e154` included the small
ordinary-trigger fixture and revised cancellation/explicit trigger
activation. Before a browser action, I read its actual fixture and observed
handwritten inline JavaScript assigning the request's mode and run ID, with
query inputs directly interpolated into HTML. This violated the project
fixture-authoring rule. The preview was retired before root interaction.
Repair routes run configuration through the compiled Lykn driver, limits
accepted fixture input, and starts fresh receiver keys. The earlier 12
preflight zero counter reads demonstrate no executed case.

## First three-transport ordinary trigger smoke

Exact `185c7f2dbf1ca8ff3ff7bc8d6471560209a66f92`. I independently hashed the
retained actual served bodies. Packaged runtime SHA-256
`e61a3a01af5e363fb5905d2047364fe96751e23fd28cd2c934867af5b4955b8d`,
genuine classic bundle from the staged browser adapter
`39912d0d3d46a84deaf998278adeb2753823f36daf21880cecfb1f4f027668ff`,
and upstream `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`.
Actual served runner SHA-256
`0ca986131497da8f15306e50a692ec9a2959276d1305e63f094dac07d268ca3c`,
ESM driver `78903918c15d17f50197a81392ff3d160291eb4c6ce9be5278a5d937d35994bd`,
and global driver
`4161b7bdac0a44beb27e11ea17d94fe6ac57e5f2f3dd1e9d6a564e7d27b9bc25`.
Settings are read in compiled Lykn with validated fixture modes and opaque IDs.

The loopback server used four fresh count keys for each mode. Upstream run
`E5D9A935-34F4-4C87-8AAA-ADD95207E0CD`, ESM
`ACF51DA7-CA8A-4E69-B407-A21CA442E653`, genuine classic
`1409F943-E3C5-48FF-B0C5-A03426B84C31`. I clicked Run once natively per
page, then the compiled Lykn scenario issued eight programmatic DOM actions
per run. Every page reached Complete. The DOM showed `updated` in each of
the four intended result regions. Twelve independent direct receiver reads
corroborated the following four counts for each transport. All observed
requests were GET with HX-Request true, the indicated action, and empty body.

| Case | Programmatic inputs exercising actual product | HTTP count |
| --- | --- | ---: |
| default | One click on default button | 1 |
| once | Two clicks on action with `click once` | 1 |
| multi | Click and real synthetic CustomEvent on the same action | 2 |
| changed | Two distinct input values and a repeated final value | 2 |

Three native clicks started the runs, and 24 programmatic actions exercised
the product. This scoped smoke observes four counts and the resulting DOM.
The underlying ordinary trigger declarations, source-native cancellation,
multiple list/field semantics, and public form submitter assertions retain
their separate evidence obligations.

Canonical `make check` at the same exact `185c7f2d` passed independently.
Build, lint, 1,662 tests with 76 steps and 482 documentation tests completed
with exit 0, and the detached checkout remained clean. Log
`/private/tmp/lykn-p09-a03-gate.ssmkTR/s04-185c7f2d-preliminary-make-check.log`.

## Expanded runner held for fixture initialization order

The next fixture commit `0c97a38506b4f13337dbb1a7680a9bf9aeb4aa87` compiled
and bundled. Before any interaction, review identified that its runner
accesses `workArea` before the same block's binding. The emitted JavaScript
would fail at that reference. No root browser run or case count is credited
to this candidate. The fixture reorder has separate source identity.

## Cache and filter browser comparison with two fixture discrepancies

Exact source `2597874f6401cedc2cf0915abe13f07e0470ce22` at the released
8118 server lease. CC's HTTP receipt identified packaged runtime
`f875cffbe2083306c539850808ad0dc616e0251ed00484f9dc3837af3574c7f5`,
genuine IIFE `ad5c614eb20282c323df55041ef84664f4cd6c16547dd036ba1a7972f5bbadc8`,
runner `7c07a3c5734a9aaec7653f9639a5c3e1573bcabf92adf844941a6a87da1b151b`,
and upstream `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`
as the actual served SHA-256 values. Fresh runs `s04-tr02-20261214-upstream-01`,
`s04-tr02-20261214-esm-01` and `s04-tr02-20261214-global-01` each used one
native Run click and 24 separate programmatic DOM actions in the compiled
Lykn driver. All 40 checks per mode executed. On the fixture's original
expectations, upstream passed 37, ESM 38, and IIFE 38.

Independently read all 51 real HTTP receiver keys. Counts were identical in
all three modes. Actual requests were GET, with the expected mode, run ID,
case, and path, `HX-Request: true`, and an empty body. Zero-result keys each
returned a null request.

| Cases in receiver order | Counts in each mode |
| --- | --- |
| default, once, multi, changed, cache-mutation | 1, 1, 2, 2, 1 |
| filter-false, filter-true, filter-compound, filter-this | 0, 1, 1, 1 |
| filter-global-function, filter-global-property, filter-strict-nonboolean, filter-empty | 1, 1, 0, 1 |
| filter-eval-denied, filter-runtime-error, trigger-option-error, filter-syntax-error | 1, 0, 0, 1 |

There were 45 actual requests across modes. Runtime filter failure reported
one `htmx:eventFilter:error`, TypeError on body, with the attempted source
` return (function(event){ return (((event.foo) ? (event.foo) : (window.foo)).bar)})`
and zero requests. Filter construction failure reported SyntaxError on body,
attempted source ` return (function(event){ return ({)})`, and one request when
the event was dispatched afterward. These actual observations match upstream.

`TR01-token-error-token` expected `once` but observed a single U+0020 space in
every mode. `TR01-token-error-payload` also used the same guessed token in a
conjunction and failed in all three. Its target, error string, and count
require their own assertions after correcting the fixture. Cache array/spec
identity and the caller-mutated spec carried by the actual event passed in
all three. `TR01-cache-listener-identity` observed `false` upstream and `true`
in both local modes. The fixture called `api.process(cacheOwner)` immediately
after dispatch started the actual request. Upstream synchronously adds its
request class to the action owner by default, and its reinit hash includes
nonempty class attributes. This run does not isolate idle reprocessing. A
fresh comparison needs a known unchanged idle owner and an actual changed
attribute control. The seven original deviations remain in the record.

Independent preliminary `make check` at exact `2597874f` exited 0. It
completed build/lint, 1,662 tests with 76 steps and 482 documentation tests.
The detached disposable checkout remained clean. Log
`/private/tmp/lykn-p09-a03-gate.ssmkTR/s04-2597874f-preliminary-make-check.log`.

## Corrected cache and filter browser comparison

Exact `61940541b9570174d9f0628af09dcdf2ef1e2e3f` was the fixture-only
correction. CC's raw/served hash receipt identifies runner
`e641eb6c89eb80c431b777eac08d964412bc059b8682e0e7954cb78709d01841`
and cases `635b6eef37f4b65e6ae46bbbc4fb86df7d34f104f71bd647640dd7022d3a6541`.
The actual staged runtime, genuine staged-adapter IIFE and frozen upstream
hashes stayed the same as the `2597874f` group. The independently observed
in-app mode/run keys were `s04-tr04-20261214-upstream-02`,
`s04-tr04-20261214-esm-02` and `s04-tr04-20261214-global-02`.

All three displayed Complete. Each executed and passed its 50 assertions
(31 scalars and 19 HTTP counts), for 150 of 150 in this group. Three native
Run clicks started the runs, and the Lykn controller issued 26 actual
programmatic DOM actions per mode, for 78 programmatic actions. Independently
read all 57 real receiver keys. Counts per mode in listed order were:

| Cases in receiver order | Counts in each mode |
| --- | --- |
| default, once, multi, changed, cache-mutation | 1, 1, 2, 2, 1 |
| filter-false, filter-true, filter-compound, filter-this | 0, 1, 1, 1 |
| filter-global-function, filter-global-property, filter-strict-nonboolean | 1, 1, 0 |
| filter-event-false-global-true, filter-event-false-global-false, filter-empty | 1, 0, 1 |
| filter-eval-denied, filter-runtime-error, trigger-option-error, filter-syntax-error | 1, 0, 0, 1 |

There were 48 actual GET requests, all with matching run, mode, case and
path, `HX-Request: true`, and empty body. Each zero key returned a null
request. The observed runtime and construction errors kept the same type,
owner and attempted source as the prior comparison, with 0 and 1 respective
requests. Changing `window.foo` from true to false while each actual event
explicitly supplied `foo: false` changed the count from one to zero.

Every mode kept the actual node record and both registered listener functions
during the first idle reprocess. On an actual nonempty attribute change the
record remained and both registered functions changed. Another unchanged
idle process kept the new listener array. The later request used the exact
caller-mutated cached spec. The split unknown-option receipt independently
observed one event, the actual owner, `htmx:syntax:error` as the error field,
and a single U+0020 space as the token. These observations isolate the
previous timing and token-oracle discrepancies. Native default behavior,
submitter and form wires, intermediate changed/from/once observations and
the remainder of the assigned assertion map still have separate obligations.

## Preliminary submitter source checkpoint

Exact `4e5dee9c4c78dfa5f0a6136670dc9a52b289adc5` changes only
`lib/htmx/runtime.lykn` from `61940541`. Source inspection confirmed that raw
route/verb use the initially tracked submitter, whereas the later values phase
clears a detached tracked control and otherwise falls back only to a button
request owner. The prior click-target lookup was removed. Request configuration
retains the original event value. Independent preliminary `make check` exited
0 with 1,662 tests, 76 steps, 482 docs, build and lint, and the exact detached
checkout was clean. Log
`/private/tmp/lykn-p09-a03-gate.ssmkTR/s04-4e5dee9c-preliminary-make-check.log`.
These checks precede the browser and wire observations for the native packet.

## Native submitter route and values comparison

Exact source `439bf01510ad81639da4c3f5bd686d3c4121a33f` contains only fixture
changes after the submitter source checkpoint. CC's compiled/raw/staged
HTTP hash receipt identifies the actual served runner
`f1fe0c7636ff5ab9d60cdbb28ef8d5a5de6cad9c771e01ce7d274e53fd8b1982`,
cases `e52589aa1085255dc4229c776cc34bb257966dff1ffb29c88396995ea178b63b`,
runtime `4aade131a8e0ea95fbf310abf88f21ceebb569ca02e36ff746767187306f668c`,
and genuine IIFE `34450eebf97648ca7179bc0a9c2d3c8da2036049bfdf01e7d5deb6f9453cd14f`.
The upstream script hash stayed unchanged. Fresh in-app mode/run pairs were
`s04-tr05nat-20261214-upstream-01`, `s04-tr05nat-20261214-esm-01`, and
`s04-tr05nat-20261214-global-01`.

All three displayed Complete, with 74 of 74 executed and passed apiece
(51 scalar checks and 23 HTTP count checks). The run used nine native CUA
clicks, including one Run and two product-control clicks per mode. The
Lykn runner also used 28 programmatic DOM actions per mode, 84 total, kept
separate from native input. Both native control clicks had `isTrusted: true`.
The actual clicked control was tracked before and after removal, and its
tracked value was cleared by the request's values phase. The normal
custom event for the later form action was an explicitly programmatic step.

Independent direct HTTP reads confirmed all 69 receiver keys and all 57
actual requests (16 GET, two POST and one PATCH per mode). The old 19 HTTP
counts remained identical to the prior group. The added wire cases agreed:

| Receiver case | Count per mode | HTTP method and body | HX-Trigger |
| --- | ---: | --- | --- |
| owner-button-custom | 1 | POST `ownerButton=ownerValue` | `owner-button-custom` |
| from-button-owner-div | 1 | POST with empty body | `from-button-owner-div` |
| detached-route-override | 1 | PATCH with empty body | `detached-form-owner` |
| detached-default-route | 0 | No request | No request |

All received requests had `HX-Request: true` and the exact mode/run/case
path. The detached form had a different default method and receiver key, so
the actual PATCH and untouched default key discriminate both overrides.
The source button and request DIV are separate and outside related forms,
so the empty request body rules out an unrelated button fallback. This group
adds bounded submitter and one `from` witness. It does not yet cover the
remaining native focus/blur/default controls, shared native regressions,
all from/target/changed/cleanup cases or the sealed Slice04 close.

## Original request-construction regressions on the S04 runtime

I rebuilt and staged exact `439bf01510ad81639da4c3f5bd686d3c4121a33f`
independently. Git confirms the original `test/fixtures/htmx-browser/`
directory is unchanged from released `fede5999`. The disposable copied server
changed only the bind port from 8116 to 8121, leaving the unknown 8116 process
untouched. Observer and ESM driver used the real pinned compiler. The
task-scoped Deno cache lacked the native bundler dependency and a network
lookup failed. This independent browser comparison used the previously proven
actual IIFE from the same exact package input. Independent hashes of the
isolated and active stage matched for `browser.js`, `mod.js` and `runtime.js`
before copying. HTTP hashes independently matched the prior 439bf runtime
and classic, the frozen upstream minified script, and observer
`18e90fa90a875e6f99601fd86cbfea3dc1f13684e229805d221e80209b6b5a34`.

Each of upstream, packaged ESM and genuine IIFE used one native click per
form on three fresh zero-count cases. All nine completed with one selected
fragment, zero decoy fragments and one each of `beforeOnLoad`, `beforeSwap`,
`afterSwap`, `afterSettle`, `afterRequest` and `afterOnLoad`. The first
locator waited for the original response marker. I inspected the already
completed run, observed the fixture's deliberate mutated marker, and retained
that receipt without resubmitting. Subsequent runs waited for observer status.

Independent reads of all nine real receiver keys agreed. The first projection
used source field spellings, so I corrected it for the compiled JSON's camel
case keys using the same bodies. Every key reported one request with
`HX-Request: true`, `HX-Trigger: request-form`, `HX-Target: swap-target` and
the matching current URL. The common ordered URL-encoded values were
`tag=red&tag=blue&checked=yes&radio=left&colors=red&colors=blue&note=two%20words%20%26%20plus%2B`.

| Original case | Exact observed wire behavior in each mode |
| --- | --- |
| submitter-collision-post | POST to the original receiver. Body began `intent=draft&`, then the common values, then `&intent=save`. |
| submitter-collision-get | GET query appended the common values and `&intent=save`, with no draft. Empty body, no entity and no Content-Type. |
| submitter-override | PATCH to the exact `source=submitter` receiver URL. Body was the common values followed by `&intent=normal`. |

POST and PATCH carried `application/x-www-form-urlencoded` and a real
entity. I stopped the owned 8121 process after the direct reads. Product and
tracked fixture source were untouched during these replays.

## Native Tab focus, changed progression and per-owner once

Exact `5d79f03fb7ab2c39c95e9e864eb2f0028eed7fac` preserves the reviewed 4e5
product runtime and actual staged-module/classic bytes. The CC HTTP receipt
identifies actual served cases
`a53a2f54bed1f01722e14ade55106c3dee6ce2cb4cfe4fb34db57528e64cdfaa`
and runner `22df9e9c9b8361385f1895dafe010a01f1f84c23ef6d34b6e3449ab93bbf28c1`.
Fresh in-app keys were `s04-focus2-20261214-upstream-01`,
`s04-focus2-20261214-esm-01`, and `s04-focus2-20261214-global-01`.

All three displayed Complete with 102 of 102 executed and passed per mode
(76 scalars and 26 HTTP count rows). I separately observed before and after
each key action that actual focus went from `run-cases` to
`arc03-native-focus-button` to `arc03-native-focus-neutral`. There were
nine native clicks and six native Tabs in total, with no extra anchor click.
The runner used 33 programmatic DOM click/dispatch actions and two separate
`requestSubmit()` calls per mode. The native `focusin` and `focusout` were
trusted, both observed `SubmitEvent.submitter` values were null, and the
focused button remained tracked through the first request. In every mode
the first POST body was `focusSubmit=focusValue`, and the second POST was
empty with the tracked state cleared. The first body was observed by the
fixture's actual intermediate receiver read before the second native Tab.
The direct postflight endpoint retains the most recent request only.

The existing `changed` owner returned actual intermediate counts 0, 1, 2, 2.
On the same real count key the two once specs yielded 1 then still 1 and
the final postflight stayed at 1. A separate once owner made one request
after two dispatched events. Independently read all 78 postflight receiver
keys. Expected identities, counts, GET/POST/PATCH, response request paths,
content and HX fields agreed for all. Each mode made 23 actual requests
(18 GET, four POST and one PATCH). All 23 original count keys stayed at
their established values, with new counts `once-node-first=1`,
`once-other-owner=1`, `native-focus-submit=2` in each mode.

The focus witness uses a BUTTON and an outside neutral input. It contributes
to the assigned focus and blur obligations, with raw input/external and
inside-form controls and exact private method calls separately attributed.

Independent preliminary exact-`5d79f03f` standalone `make test-suite` began
with no `target/lykn/dist` and passed 1,662 tests with 76 steps. The canonical
`make check` then passed build/lint, the same 1,662/76 and 482 documentation
tests. Both exited 0 and left the detached checkout clean. Logs
`s04-5d79f03f-preliminary-no-dist-test-suite.log` and
`s04-5d79f03f-preliminary-make-check.log` are in the root gate directory.

## Event routing, real swap cleanup and nested native submission

Exact `259162ea4e6d977915a9115b6a95d676244ba047` preserves the 4e5 product
runtime. I independently fetched the actual fresh served assets and verified
the runner `bbaf9551d4244507c1aa4b0599c7eab9a031ea135e7206fcbb8c3cac8031bd4e`
and cases `b570180c61ebb7378a2f7d7fed6e3f2b0ddbe8699a23ba1cd4e21ce945f373fb`
against compiled raw modules. Actual upstream, local staged runtime and
genuine staged-adapter IIFE hashes matched the earlier checks. I confirmed
117 zero-count `p01` keys, then the local fixture listener exited before the
first page navigation. The browser and independent curl both observed
connection refusal and the port had no listener. No native action took place
on `p01`. CC restarted the exact fixture on the same free loopback port with
fresh `s04-259162ea-p02` mode-qualified keys. I verified all 117 empty keys
again and byte-for-byte equality on every prior hashed served asset.

The old in-app tab had become a stale connection-error page. A fresh in-app
tab successfully opened the literal recovered fixture URL. All three modes
displayed Complete, with 151 of 151 executed and passed per mode (112 scalars
plus 39 HTTP counts), or 453 checks for the group. New controls were actual
intervening tab stops. The initial upstream one-Tab cue did not match the
browser's real order. I observed where focus went, continued on the same
run using native Tabs, and confirmed the intended focus and blur. An ambiguous
selector at the shadow boundary failed before any key event. Actual native
input was seven Tabs and four clicks per mode, 33 actions total. No Run or
business submission was repeated. All three actual nested native submit
events showed a trusted event, identical submitter, default prevented, and
one POST with body `nestedSubmit=nestedValue`.

CDC and CC counted 15 programmatic DOM clicks, 41 dispatch calls (38
CustomEvent, three input Event) and two `requestSubmit()` API calls per
mode on the immutable source. Across the three modes that's 168
programmatic click/dispatch calls and six submit API calls, separately from
the 33 native actions. The detached removal is a distinct DOM mutation.
After the postflight reads, CC stopped its `p02` server and confirmed the
port free. The former session's exit diagnostics were unavailable.

Actual changed-click source checkpoints were 0, 0, 1, 1, and the click-once
with non-once foo case progressed 1, 1, 1, 1, 2. The body-owned listener's
canonical old record no longer owned `listenerInfos` after normal swap and
before dispatching the post-swap body event. The removed owner remained at
one request. Body/document/window/closest/find/next/previous and actual
shadow-root paths each sent one request. The two mixed targets sent two
serialized requests. The rejected target showed actual `consume` propagation
state during the event, no ancestor observation, and zero requests. The
accepted target sent one request. The nested submit route matched independently.

The 117 direct postflight records had the exact observed mode, run, case,
path, method, `HX-Request: true`, and applicable body. Every mode received
38 actual requests, 114 combined. New receiver counts were `changed-click=1`,
`multi-once=2`, `from-body=1`, `from-document=1`, `from-window=1`,
`from-closest=1`, `from-find=1`, `from-next=1`, `from-previous=1`,
`from-mixed-selectors=2`, `from-shadow-root=1`, `target-consume=1`, and
`native-nested-submit=1`. Prior counts remained unchanged. The nested POST
used the exact `HX-Trigger` value `arc03-nested-submit-form` in all three.
These are scoped comparison receipts. Remaining source assertions retain
their own map and evidence.

## Mixed local trigger and consumed child comparison, with parent-swap fixture failure

Exact `61ace767a6bdf2b79318edec2ccfdcd2684afa35` changes fixtures only.
I matched actual local and served runner
`736892addb9399ed8710f98c44158afaed7d4369cb749908f88c3cebc19ba8dd`
and cases `ee80aea8036a448467577109d2e01fd858627c2039b22de5116d875bb83a7b4a`.
Runtime, genuine IIFE and upstream served bytes remained identical to the
previous comparison. The new `s04-61ace767-p02` mode-qualified runs each
started with 43 zero keys, all 129 directly checked before input.

All three executed 161 checks and passed 158 under the written fixture
expectations. Native input was four clicks and eight Tabs per mode, 36 total,
with actual focus destinations verified. The three mismatches were identical
across modes: `TR04-from-body-first-settled=false`,
`TR04-from-body-detached-cleanup=false`, and `from-body-swap-parent=0` where
the expected count was one. The canonical descendant record lacked the
listener field and the first actual `from-body` request count was one.
Direct postflight reads corroborated all 129 wire keys, with only the three
parent-swap counts differing from their expected one. There were 42 actual
requests per mode, 126 total. `from-mixed-local` sent two ordered responses.
`consume-child` sent one, its parent route remained zero immediately after
that event, then the separately triggered parent sent one.

The unisolated fixture set `hx-target="this"` and `hx-swap="outerHTML"`
on the parent and omitted both attributes on the child. The source
inheritance path lets the child's first request replace the parent. This
explains the unavailable first child update, child listener cleanup already
observed, and zero request on the later explicit parent click. This is the
source-based explanation for the observed identical failures. The next
fixture must ensure the child's first response updates a separate target
or its own inner HTML while the parent remains connected, then separately
demonstrate actual parent swap, descendant cleanup and no late child wire.
The nine failed expectations remain part of this record.

## Corrected parent response ordering and recursive listener cleanup

The generated assets came from proposal `6dc7bc75`. The canonical successor
`7ae800331952983f2668ae471eb51f2e146f33f3` has the identical full tree
`576f4b5cfa2d133330e2df5828da52f1887ffa29` and identical parent `61ace767`,
with contiguous commit trailers. The old branch preserves the original
proposal and its trailer defect. No served or generated bytes were changed
during that source metadata repair. I independently matched the actual
served runner `780b866942cfcabc083686f8a8f1da08c33b235a658f3610f358c9b3137baf69`
and cases `613488e6a20bd09b2b1ca7cb2cfd7b415851a3cd4d6b7cc5411285fed23f11d7`
against raw generated modules. Actual runtime, paired upstream and genuine
classic bytes were unchanged. The real server's manual release and 15-second
timeout send were verified on separate CC warm-up keys before browser use.

I verified all 129 fresh zero keys for `s04-s652-p01`, qualified by actual
upstream, packaged ESM and classic mode. All three displayed Complete.
Every mode executed and passed 173 assertions (130 scalars and 43 HTTP count
rows), 519 scoped observations total. Native input was eight Tabs and four
clicks per mode, 36 actions, with the actual focus button and subsequent
neutral destination independently observed.

CC and CDC counted 22 programmatic `.click()` and 39 real `dispatchEvent`
invocations per mode. The `requestSubmit()` site ran twice per mode. Across
three modes this yields 183 programmatic clicks/dispatches and six submit
API calls, separate from native input. The owned server stopped once the
direct reads were complete.

In every mode the first body click reached the child afterSettle. The parent
click produced parent count 1 and child count 2. The child settled a second
time while the real parent response was held and both owners were connected.
The actual loopback release returned `released`, and the recorded response
used `holdRelease=manual`. The parent innerHTML response preserved the
parent and detached the child. The old child record retained identity and
no longer owned `listenerInfos` before the last body click. After a bounded
quiet interval, child count was still two and parent count still one.

Independently read all 129 terminal receiver keys. There were 44 actual
requests per mode, 132 in all, with matching wire method, body, requested
run/mode/case path and `HX-Request`. The two child requests used
`HX-Target: arc03-from-body-child`; the parent used the distinct
`HX-Target: arc03-from-body-parent` and recorded its manual release. The
receiver retains each key's last wire record, and the first child header
and intermediate settles were captured by the in-page actual driver before
the final independent reads. The observed child-before-parent response order
uses real HTTP holding as a declared adaptation of the source test's fake
server order, with scheduling and other detached-response cases still under
their own obligations.

The independent exact-7ae detached checkout began without staged dist.
Standalone `make test-suite` passed 1,662 tests and 76 steps. Canonical
`make check` subsequently passed the same 1,662/76, build/lint and 482
documentation tests. Both exited 0 with a clean checkout. Logs
`s04-7ae80033-preliminary-no-dist-test-suite.log` and
`s04-7ae80033-preliminary-make-check.log` are in the root gate directory.

## Trusted browser default actions and explicit data aliases

Exact `beeb8a6ae7f3dbefefee8c2d9ed1a2450afb9288`. Independently matched real
HTTP bodies to local generated runner
`37c303cb9a0addfdebfc2325da8df4dc073bb4f7d27cd7b0fe2e6a0b006e90c2`
and cases `744063c575f3f8b4126589c84d680b5ff04d6ef6090c5934139456146877ac9d`.
Prior actual runtime, upstream and packaged-adapter IIFE were byte-identical.
All 138 keys were independently empty before browser input. The fresh,
mode-qualified runs were `s04-default2-20261214-upstream-01`,
`s04-default2-20261214-esm-01` and `s04-default2-20261214-global-01`.

Every mode displayed Complete and passed all 188 executed checks (142
scalars and 46 wire counts), for 564 observations in the scoped comparison.
Each mode used seven native clicks and nine Tabs, one Select All chord and a
12-character actual keyboard typing sequence. I observed the full initial
selection, the actual edited value `changedValue`, the visible pre-blur real
count 0 and the actual neutral focus destination after Tab. The page showed
trusted focus, input and change events. The native SubmitEvent was trusted
and its default prevented by the product, and the neutral form
`data-hx-trigger="click"` was exercised using a trusted click without a
submit-button activation. Each of the three new cases sent one request.

Independent terminal HTTP reads matched all 138 real keys, with 141 actual
requests, 47 per mode, and exact paths and `HX-Request: true`. The default
form POST sent `defaultForm=submitValue` with `HX-Trigger:
arc03-native-default-form`; the default input POST sent
`defaultInput=changedValue` with `HX-Trigger: arc03-native-default-input`.
The explicit `data-hx-*` form action sent one GET with an empty body and
`HX-Trigger: arc03-native-data-alias-form`. Earlier receiver keys matched
the preceding response-order group. The default native witnesses establish
the ordinary submit/change behavior, with exact private spec array calls
still retaining their internal API disposition.

## Focused submit INPUT, inside-form blur, and removal during click

Exact `ab096be1498f70d204feb893c50737de11c3f3ae` adds the query-selected
compact `native-regressions` page. Actual served runner
`0b23646a02d401b91cb1b96019716598a54e23a5ac8deb37fe0c317cfd484df3`
and cases `ebaccf7a6b2fbb51a6cc676a16e623214bcd8ef34f5cd430be4448781d6ee7af`
matched the generated raw inputs independently. The staged runtime, real
classic IIFE and actual upstream stayed byte-identical. I independently
verified all nine fresh empty receiver keys for mode-qualified
`s04-regress-p02-upstream`, `s04-regress-p02-esm` and `s04-regress-p02-global`.

Each mode displayed Complete with 19 of 19 actual executed checks (16
explicit observations and three count rows), 57 scoped observations total.
I used four native actions per mode, a Run click, a Tab, a Shift+Tab and the
button-removal click. The positive focus landed on a real submit INPUT,
and the reverse Tab landed on the ordinary `foo` field in the same form.
Two actual programmatic `requestSubmit()` calls per mode were separate from
native input. Both use no argument. The first live POST was captured by
the fixture before the next browser action and contained
`foo=bar&do=rey&s1=bar`. The trusted focusout cleared the tracked submitter,
and the second actual POST contained `foo=bar&do=rey`. The real native
submission events reported null submitters.

The actual removal click was trusted, and the button was disconnected
synchronously in its target handler and still disconnected at form bubble.
The form remained connected. No native submit, error or actual request was
observed for the removal action. Independent direct reads confirmed all nine
postflight keys, six actual POSTs in all, two for each focused-form key. The
last entity was `foo=bar&do=rey`, with the exact target
`arc03-native-input-result` and trigger `arc03-native-input-form` in all modes.
Both other keys in every mode remained zero with null requests. Direct reads
corroborate the terminal body and count, while the first request's body comes
from the actual intermediate read. The focused cases retain their named
private API follow-through distinct from these normal request witnesses.

## Affected earlier DOM and wildcard regression replays

I independently rebuilt/staged exact `ab096be1498f70d204feb893c50737de11c3f3ae`
in the disposable checkout. Both `examples/htmx/arc03-dom` and
`examples/htmx/arc03-config` are byte-identical to accepted `57b91ad0`.
The current DOM fixture includes the earlier accepted S02 additions, so
I used its preserved S01 cases rather than claiming its whole directory
matches the original S01 tree. The disposable DOM server changed only its
port to 8121; the existing config server took 8122 as its normal argument.
I confirmed both ports free first and used the real frozen compiler and
original Lykn fixture modules. I copied the previously verified actual IIFE
after independently matching its fresh stage inputs. Both HTTP servers
returned the byte-identical current runtime, genuine IIFE and frozen upstream
script. Actual DOM observer hash was
`4734662bbb298df3ee0352dd9ce164876a56ef279419ce4658764e03dd02849d` and config
observer `74e812296dd88cb1c784b12d3af7c5b2a76af58f059a67544ac092a65c6f284e`.

I checked 26 incoming zero keys and then 20 native pages, using 30 actual
clicks. The fixture separately issued four real programmatic retained-node
clicks. The paired witnesses were:

| Cases | Actual comparison |
| --- | --- |
| DOM verb reinit, upstream/ESM/IIFE | Two before/after process pairs and one DELETE to the new action, with an empty entity. The old GET key stayed zero. |
| DOM beforeProcess mutation, all three | Two process pairs and one GET to the changed action. The original `/fail` key stayed zero. |
| DOM dynamic disable, all three | The action was initialized, later produced cleanup on the actual click, and both response and stale keys stayed quiet. |
| Wildcard cleanup, upstream/ESM | Two actual replacements and clicks on both inserted controls. Final handler count two. Both retained old controls observed disconnected and their programmatic clicks had no effect. |
| Dynamic own/ancestor disable, upstream/ESM | Before the second click, I checked the actual owning button or ancestor's `hx-disable`. The receipts showed two clicks, one initial handler invocation, one final and one GET. |
| Detached fragment, upstream/ESM | Actual node type 11, one process event while disconnected before append, then native activation and one GET. The wildcard handler ran and the connected target became `updated-response`. |
| Open ShadowRoot action, upstream/ESM/IIFE | The connected native shadow action ran its handler, sent one GET and updated its own text. |

The 26 terminal independent reads corroborated 19 actual HTTP requests,
expected methods, empty bodies, target/trigger headers and paths, and null
records for every zero control. The two servers expose the recorded request
path under different JSON field names. The first comparison used the DOM
field name for both. I corrected the interpretation and repeated only the
read-only receiver queries. No browser action was repeated. Both owned
loopback sessions were stopped after the final reads.

## Native date, link and form default cancellation

Exact `620bca9aab7846fe1195211bc3575954c4653565`, selected via the independent
`native-cancellations` page. I matched actual served runner
`608bd14370fe0f7cdd31ab93d191825f208f460a39c4df00700f4c3862c222e6`
and cases `4ad5b282561f23f0a4ffa12c31e6ed7f96efc6fb319d60032fa9a228dfdd6d0a`
against compiled raw modules. Actual packaged runtime, genuine classic
IIFE and frozen upstream stayed byte-identical. All 24 keys on fresh
`s04-cancel-p02-upstream`, `s04-cancel-p02-esm`, `s04-cancel-p02-global`
runs were independently empty before browser input.

Each mode displayed Complete with 43 of 43 executed and passed (35
observations plus eight receiver count rows), 129 scoped observations.
Nine actual clicks per mode included the Run click and eight product
controls. There were 27 native actions and no programmatic clicks, dispatches
or form submissions in this group. The page stayed at its exact original
fixture URL throughout all clicks. The fallback route was available as a real
link/form destination, with no fixture prevention to hide a product failure.

| Source witness | Observed behavior in all three modes |
| --- | --- |
| 274 date input and `from:body` sibling form | Trusted date click, `defaultPrevented=false`, initially live page remained and the receiver was zero. |
| 324 nested button in an htmx link | Trusted click, link default prevented, one GET from the link owner. |
| 345 htmx button in a link | Trusted click, link default prevented, one GET from the button owner. |
| 366 nested span inside htmx submit button | Trusted exact span click, button default prevented, no native submit and one GET. |
| 388 htmx span inside submit button | Trusted exact span click, button default prevented, no native submit and one GET. |
| 410 submit input with external submit listener | Actual trusted SubmitEvent, default prevented, one POST from the external owner. |
| 432 submit button with external click listener | Trusted click, default prevented, no native submit and one POST. |
| 454 link with external click listener | Trusted click, default prevented and one GET. |

Independent direct reads confirmed all 24 terminal receiver keys and 21
actual requests, five GET and two POST per mode, each with its recorded
exact mode/run/key path and `HX-Request: true`. The expected target headers
matched, and the two external owners without IDs naturally had null
HX-Trigger. Zero controls had null requests. The two actual nested-span
clicks used the target span rather than the ancestor button selector.

## Full raw trigger parser and public cache example matrices

Exact `5b116009c83d911049cbdcb6f227a94c8e08bc31` serves real generated
runner `f4cd3fed4c09bf330724d684e53429578db7034371197e6cf13fcacc0a6944c6`
and cases `3d8c8a209a7dd7e1120eb53b32c1e71068dead8202353e45d8ef1ff75b6e17f4`,
both independently matched to local compiled raw inputs. The actual staged
runtime, classic IIFE and upstream reference were byte-identical to prior
verified assets. Fresh independent `s04-parser-p04-upstream`,
`s04-parser-p04-esm` and `s04-parser-p04-global` receiver keys were empty.

In the in-app browser, each run used one native Run click. There were two
distinct real programmatic DOM click Event dispatches per run for the
default fallback observations. All three displayed Complete and passed
all 63 executed assertions apiece, 189 scoped observations in all. The
22 pinned parser vectors were observed through actual initialization and
caller-owned public raw-string cache values. Ordinary listener arrays were
asserted for the 21 applicable vectors. Each zero `every` interval kept the
ordinary literal `every` listener. The positive polling interval was checked
as a parsed field only, with actual timed delivery allocated to Slice11.

The empty attribute and the two-space attribute both yielded an actual
default click Event `triggerSpec` equal to `{"trigger":"click"}`. The first
cache retained 21 entries across the 22 vectors. The separately reset,
caller-controlled cache retained all 13 pinned literals and exactly 13
keys, and the old public cache was restored. All three terminal independent
`parser-no-request` keys remained zero with null request. This establishes
the public cache and ordinary runtime evidence. Exact private spec accessor
calls retain their Slice09 disposition.

## Changed-history fixture held on browser module linkage

Exact `98d2bfd7e5faa1e69c1b6c8920942260f83a88c7` adds five fixture files
for the source changed-value histories. I independently matched the served
runner `9b7089c9fad642708059d1ef4cff1aba8a464ab0d054cc095dc6fb4ba67ac025`
and cases `9130a257e262398e6e0174f4915aff26e031e256baaa1098e9c9ec55ce5179cd`
to the generated raw modules. The served package runtime, genuine IIFE and
upstream reference remained byte-identical. All 15 `s04-changed-p04` keys
across three modes and five cases were fresh and empty.

The first upstream page for `assertion-changed-20` received one native Run
click. It stayed Ready and rendered no receipt through the 11-second UI
deadline. In-app browser diagnostics attributed the module load failure to
`/driver-global.js`: the requested `/runner.js` did not provide
`runChangedDom`. Direct immutable source inspection shows both real drivers
import `run-changed-dom`, while the runner's final export form omits it.
The emitted runner's actual export list likewise omitted `runChangedDom`.
Individual syntax bundles had exited 0 with the imported module external,
which did not verify the cross-module export. No programmatic stimuli ran,
and no other mode or case received a Run click. I independently re-read all
15 actual receiver keys and every record stayed at count zero and null
request.

The attempt records one native controller input, zero changed-history
assertions executed, and zero product requests. This frozen fixture return
occurred at the adopted five-iteration cap. The source was left at the
frozen checkpoint and its fix/remaining proof await the recorded cap decision.

## Independent linkage reproduction and unaffected canonical gates

On the exact detached `98d2bfd7` checkout I verified there was no staged
`target/lykn/dist` before standalone `make test-suite`. That suite passed
1,662 tests and 76 steps. Subsequent `make check` also passed build/lint,
1,662 tests and 76 steps, and 482 documentation tests. Both exited 0 and
left the checkout clean. Logs in the root gate directory are
`s04-98d2bfd7-no-dist-test-suite.log` and `s04-98d2bfd7-make-check.log`.
Those canonical checks provide separate build/lint/test evidence. The
specific fixture linkage still fails.

I copied the immutable generated fixture inputs to ignored disposable
paths, verified runner/cases against the previously fetched real HTTP
bodies, checked driver hashes, and ran the actual Lykn fixture server on
free loopback 8121. Plain pinned Deno `check` resolved all the global
driver modules and exited 0. It did not detect the missing JavaScript
export. Using pinned Deno `bundle --no-config --allow-import=127.0.0.1:8121
--platform browser --format esm` on each actual HTTP driver URL, with
its complete served import graph and no `/runner.js` external, failed
with exit 1 and the same missing named `runChangedDom` export. The global
driver reports line 1 column 82, and the ESM driver line 2 column 82. The
ESM check actually resolved the generated package `mod.js` and `runtime.js`,
whose independently staged hashes match the previous product bytes. These
two checks directly demonstrate a pre-browser gate that detects this exact
failure. I stopped the disposable fixture when both checks completed. No
tracked source was edited and no failed browser case was credited.

## Approved export-only iteration06 and full in-app replay

The Operator's one-round approval and iteration prompt are recorded in
planning `ba34ecfd0b1d1ccad29349b21429644b74215862`. Candidate
`5eb2677ad25af4976ba4fd84e96dccc7bdd65e75` adds the existing function to
the runner's final export form. I independently inspected the full delta
from `98d2bfd7` and found one line in `examples/htmx/arc03-trigger/runner.lykn`.
Both drivers, the changed-case bodies, and the product are unchanged.

I independently fetched the actual assets from the frozen loopback server
at 8118 and checked raw SHA256 digests. Runner
`a83789b45ab476f17df180a86c68364dadd84942a659ece2dc9d9713cf04a6b4`, cases
`9130a257e262398e6e0174f4915aff26e031e256baaa1098e9c9ec55ce5179cd`,
global driver `6669e22d78bb34a02a7b137da1f93910bb8542cb0a05f2ae66fd4fd913bcfbab`,
ESM driver `daa0f871c42e6b0d65f1136d31249f7f403855c3a7aebe9df1c0a18cb0df5cbc`.
The actual staged mod/runtime, genuine classic IIFE and pinned upstream
bytes retained their previously recorded hashes.

Pinned Deno2.9.6 bundled both complete HTTP module graphs using targeted
loopback reload and `--allow-import=127.0.0.1:8118`, with no externals.
Global linked three modules, exit0, SHA256
`15757b90cb1485221a251d9424760b9a1f6f091aba3a8de4a59a01d9a1442ce4`.
ESM linked five modules including the real package mod/runtime, exit0,
SHA256 `d9adae7bffa1e92c1fed2dcb004cc0cc20fd7521b8de04364261f251aac6b8ef`.
The named export defect is resolved at the served module boundary.

Independent direct preflight of all15 `s04-changed-p06-{upstream,esm,global}`
receiver keys found count0 and null requests. In the in-app browser I made
one native Run click per exact case URL, with no repeats or submissions.
The fixture executed 4/4/8/8/8 authored DOM input clicks per mode. I compared
each case's computed assertion vectors across upstream2.0.11, packaged
ESM and genuine classic. All three vectors matched, including failures.

| Source case | Per-mode result | Passed / executed | Final real GET count |
| --- | --- | --- | --- |
| 20 | Complete | 13/13 | 1 |
| 43 | Complete | 13/13 | 1 |
| 68 | Complete | 25/25 | 2 |
| 111 | Failed | 34/37 | 4 |
| 154 | Complete | 25/25 | 2 |

Twelve complete pages and three failed pages. Actual denominator 339
assertions, 330 passed, nine failed. The forecast342 assumed 38 checks for
case111; the actual emitted and executed count is37 in all three modes.
Case111 positive synchronous `htmx:configRequest` owner order was a,b and
then a,b,a,b. Its real target displayed `Requests: 1`, `Requests: 2`,
`Requests: 3` and `Requests: 4` at the four response checkpoints. Its zero
and unchanged click histories matched, and the first manual release composite
passed. The same three observations failed in each mode.

- `wire-owner-pair-first` saw only owner a in the pre-release history.
- `wire-owner-pair-final` saw owners a,b,a in the next pre-release history.
- `final-pair-released` returned false. This source expression also requires
  the earlier `fourth-count` wait to have observed four requests, so its
  failure does not independently establish a failed manual release.

Independent final reads of the15 actual receiver keys confirmed 30 GETs,
all with `HX-Request: true`. For all three case111 runs `/history` returned
the four true requests in a,b,a,b order; all four `holdRelease` values were
`manual`, with target `arc03-changed-target`, empty body and the exact
mode/run/case URL. Raw JSON was retained in the root gate directory as
`p06-history-{upstream,esm,global}-111.json` and `p06-post-*.json`. The history
SHA256 for upstream was
`b8162a6b6fc340e272a75c5f450cf68be72a4b5081aeff98ef725b0a810b497f`, ESM
`490d584576569c95d82aeb1139f28295654304cb2db5ebfa3acc657cebf3ee1e`, classic
`2a7df31ba5e71c49b7502edfae3330046c8cf39f1fb6738a93ce68df58768121`.

The frozen runner waits up to five seconds for both simultaneous same-URL
GETs to reach the server before releasing either response. The compiled
server awaits the gate before constructing its Response, including the
`Cache-Control: no-store` header. The observations fit a same-URL browser
transport serialization boundary. Chromium documents cache locking by URL.
This is a plausible mechanism, unconfirmed for this test because no controlled
transport comparison ran. [Chromium network request lifecycle](https://chromium.googlesource.com/chromium/src/%2Bshow/accb28ab5/net/docs/life-of-a-url-request.md)

Preserve both early history failures. The upstream
source at line111 observes final response text2 and4 after each response
flush, with two exact same-URL owners. The fixture adds intermediate real
pending and release controls to adapt that test.

On the exact clean detached candidate my standalone `make test-suite`
started with no staged dist and passed1662 tests/76 steps, exit0. Canonical
`make check` passed build/lint,1662 tests/76 steps and482 documentation tests,
exit0, and left the checkout clean. Logs `s04-5eb2677a-no-dist-test-suite.log`
and `s04-5eb2677a-make-check.log` are in the root gate directory. These gates
and the resolved linkage do not satisfy the failed integrated witness.
No follow-up source edit, rerun or adjusted oracle was executed.

## Iteration07 upstream-only streaming-body trial

The approved prompt is planning commit `1453381127d3ca1ed95fb1e1283e08061dee35f3`.
I reviewed exact clean source `64fad26585cd05e5af600196081708890e6c62ef`
and the two-path delta from `5eb2677a`. The server uses a native `Response`
with a held `ReadableStream` body for case111. The original runner stimuli,
paths, waits and 37 assertions are preserved. The new observations read real
XHR headers, origin hold state and target text. Product modules are unchanged.

I independently fetched the eight served assets. The new runner's SHA256 was
`edeed1cd53958970eafa7960b1f279228b6c0ccb8649b1d7a70f74ff33986166`.
The remaining seven assets, including the upstream script, both drivers, the
cases, and actual mod/runtime/classic package bytes, matched iteration06.
The first attempt at loopback-prefix cache reload returned the exact old
bundle hashes and lacked the new header check. Repeating with pinned Deno2.9.6
and comma-separated exact module URLs in `--reload` downloaded every module.
Both real HTTP graphs linked with no externals and contained the new check.
Global linked three modules, SHA256
`ff08ee35d4ed3a76e579f83d3241de86f8b171c1eede52cde18b21607585c658`.
ESM linked five modules, SHA256
`addb6159058651c89570e5e09bcfb4bb5b039a9c456e062bc2e8ff5d58b88f07`.
The cached attempt was discarded as evidence for this candidate.

CC's manual warm-up on `s04-iter07-warm-manual-3` observed the native HTTP
200, `Cache-Control: no-store`, `Content-Type: text/html; charset=utf-8` and
chunked headers with origin state `pending` and body output still absent.
I inspected the captured headers and released body (`Requests: 1`) and
independently fetched the real warm-up history with final `manual` state.
The warm-up identity is distinct from the browser keys. Earlier manual
warm-up attempts and the genuine timeout remain in CC's reproduction.

The fresh `s04-iter07-upstream-01` key was count0/request:null. The in-app
page received exactly one native Run and the runner executed eight authored
DOM input clicks. It displayed **Failed, 40/42**. All 37 original assertions
passed, as did the two target-held observations and four-response timing
observation. Two additional real XHR pre-release assertions failed.

| Check | Observed XHR headers | Observed origin hold states | Result |
| --- | --- | --- | --- |
| `TR01-changed-111-headers-first-pair` | `[]` | `pending,pending` | Failed |
| `TR01-changed-111-headers-second-pair` | `[]` | `manual,manual,pending,pending` | Failed |

Both same-URL requests had reached the server at each pre-release checkpoint.
The owner histories were a,b and then a,b,a,b. The synchronous configRequest
owner order matched. Before each pair release the actual target showed empty
text, then `Requests: 2`. After the four ordered releases it showed `Requests:
1`, `Requests: 2`, `Requests: 3`, and `Requests: 4` at the respective original
checkpoints. Both original manual-release composites passed. The real browser
event handler subsequently recorded each owner's native status200/no-store
HTML/chunked response at readyState2 and DONE at readyState4. The measured
state2-to-4 intervals in order were 0.20, 0.30, 0.20 and 0.40 ms. The browser
snapshots establish when the observer had recorded the events. They alone do
not establish when the networking layer received headers or explain why the
XHR events were absent at the pre-release checkpoints.

I independently fetched the real upstream final history and count. The four
same-URL GETs had the expected a,b,a,b owners, empty bodies, `HX-Request: true`,
the exact `arc03-changed-target` target, and all four `manual` release records.
The saved real receipt is `p07-upstream-history.json` in the root gate
directory, SHA256 `b8eacd6cff79cd80276932b3c6bb27b5edb23173b9024e734c771ff7427e524c`.
The candidate ESM and classic keys `s04-iter07-esm-01` and
`s04-iter07-global-01` both remained count0 and null request. The failed
upstream prerequisite stopped browser progression. There was no rerun or
additional stream variant. The previous iteration06 failures remain separate
and preserved.

Independent standalone `make test-suite` on the exact checkout with no
staged dist passed 1,662 tests and 76 steps, exit0. The subsequent canonical
`make check` passed build, lint, 1,662 tests, 76 steps and 482 documentation
tests, exit0. The detached checkout stayed clean at `64fad265`. Exact logs
are `s04-64fad265-no-dist-test-suite.log` and `s04-64fad265-make-check.log`
in the root gate directory. The owned fixture server was stopped after its
explicit release, and 8118 has no listener.

## Approved same-byte ESM and classic replay of case111

The scoped diagnostic decision was recorded before restart in planning
`66e659156d5b0d1f8103b44a34425b45ab539fe0`. The source remained clean at
`64fad26585cd05e5af600196081708890e6c62ef`. I independently checked the
compiled server digest `475f91b6286c1252ff5700b5fdadfc1229c543fc76872c818fd71efd32f9773a`
and byte-compared all eight fetched assets to the upstream trial. They matched.
Both 3-module and 5-module HTTP driver graphs were linked again with exact
URL `--reload` and their emitted bundles were byte-identical to the verified
iteration07 bundles. The fresh `s04-iter07-esm-01` and
`s04-iter07-global-01` keys were independently count0/request:null.

Each packaged mode received one native Run click and performed eight authored
programmatic input clicks. All 37 original assertions passed in both modes.
Both target-held assertions passed, with the target empty before the first
release and `Requests: 2` before the second pair. The server origins already
held both requests at each corresponding checkpoint. The synchronous owner
order and wire owner histories were a,b then a,b,a,b. Both manual-release
composites passed, with successive actual target texts `Requests: 1` through
`Requests: 4`. Both original pre-release owner-pair assertions passed.

Both pages displayed Failed. Classic passed 40/42 raw assertions. ESM passed
39/42 raw assertions. These literal check counts include the diagnostics.

| Raw check | ESM | Classic |
| --- | --- | --- |
| `TR01-changed-111-headers-first-pair` | Failed, `[[],["pending","pending"]]` | Failed, `[[],["pending","pending"]]` |
| `TR01-changed-111-headers-second-pair` | Failed, `[[],["manual","manual","pending","pending"]]` | Failed, `[[],["manual","manual","pending","pending"]]` |
| `TR01-changed-111-header-framing-timing` | Failed, first measured HEADERS_RECEIVED-to-DONE interval 0.00 ms | Passed, four measured intervals 0.20/0.20/0.20/0.30 ms |

The ESM framing row records four real XHR state2 callbacks with status200,
no-store HTML/chunked response headers, and four state4 completions. The first
owner's `headersAt` and `bodyAt` were both `12430.39999961853` ms. The other
three differences were approximately 0.40, 0.20 and 0.30 ms. In the exact
emitted listener, the state2 callback creates the row with `bodyReadyState:null`
and the state4 callback mutates that same row. The aggregate assertion also
requires `bodyAt > headersAt` for every row, so the equal timestamps make its
raw Boolean false. The measured equality does not erase the distinct native
XHR states, the four real completions, or either earlier held-body checkpoint.
The clock exposes finite-resolution timestamps and the XHR states specify the
two separate observations. [High Resolution Time](https://www.w3.org/TR/hr-time/) and [XMLHttpRequest states](https://xhr.spec.whatwg.org/#states)

Independent endpoint reads confirmed four GETs per mode with expected a,b,a,b
owners, the exact same per-mode/run/case URL, `HX-Request: true`, target
`arc03-changed-target`, empty request bodies and all four manual releases.
Raw `p07-esm-replay-history.json` digest
`6c9cb362eaef3a0a0142a713cbe637b0ff90a2920e71565b3d828743cf50ebce` and
`p07-classic-replay-history.json` digest
`3bef61b8e1b004223cce7e5d21ab621cd23fe62415b2885b0d2ed241ff5e4394`
are retained in the root gate directory. The existing real curl wire proof
and exact source gates apply to the identical inputs. No third browser run,
upstream replay, fixture edit or additional stream variant occurred. I
returned the explicit server lease for shutdown after these reads.

## Original once, form activation and trigger emission cases

On exact clean `97a6bbaaa2945d9f27ae6394d87c7ed542c1a5c2`, only the five
approved fixture paths differed from `64fad265`. The fenced scratch fixture
served runner `65f70fb33150a997b455c507dd5351cdcc563748b704afd5ee56f9122887a2c1`
and cases `7a73866d0249037b535ba3b3043883088825fbe0766ba9c8977eee71afb050bb`,
both independently matched to compiled source. Upstream and the real staged
mod/runtime/classic IIFE retained the reviewed package bytes. One pre-freeze
classic URL read gave 500 while its generated adapter was still being staged.
I verified the subsequent 200 response and exact original IIFE digest before
any browser action. The complete real HTTP links downloaded the exact 3/5 URL
graphs and included the new once assertion. Global bundle
`5babc85c3e5c022ba74307be6288e51f763f2c57a84924aeaad80d5e3f9a2079`, ESM
`8617c12448d22f14a4ca7182d4da96ab8c52e85aec306fd0a59d2228f8e5151e`.

All eighteen receiver keys `s04-orig-a-{upstream,esm,global}-01` were empty.
I ran one native control click per mode in the in-app browser. Each run used
12 authored programmatic DOM clicks and one real programmatic bubbling `foo`
Event. All three displayed Complete, **39/39** each, with identical assertion
IDs, values, expectations and statuses. There were 117 passing observations,
with the following exact discriminators.

| Pinned source case | Matched observations in all modes |
| --- | --- |
| 196 | Actual target `Requests: 1` and count1 after all four clicks including the click after changing foo to bar. |
| 219 | Same four click checkpoints of text1/count1. The bubbling foo Event then reached `Requests: 2` and count2. |
| 11 and 262 | Plain and data-hx form owners had `Click Me!` before and immediately after the same-task explicit click, then `Clicked!` on the owner via real HTTP. |
| 1115 | Actual default AJAX button on BODY observer emitted one synchronous `htmx:trigger` and one configRequest from its exact owner before awaiting HTTP. Owner response `test 1` and count1 followed. |
| 1130 | Naked BUTTON emitted one synchronous bubbling `htmx:trigger` from its exact owner, with no configRequest or receiver request. |

I independently read all eighteen actual final receiver keys. Counts were
1/2/1/1/1/0 per mode and totaled18 GETs. The successful records carried
`HX-Request: true` and expected owner/target identities. The naked controls
remained count0/null. Raw `orig-a-post-*.json` files are in the root gate
directory. Source-method `htmx.trigger` and `htmx.on`/`off` checks remain S09.

The exact detached no-dist `make test-suite` passed 1,662 tests and 76 steps,
exit0. Canonical `make check` also passed those plus 482 docs, build and lint,
exit0. Log prefix `s04-97a6bbaa-` in the root gate directory. This supplies
bounded exact candidate gates and the six original-case browser observations.
I released the original-A server after verification.

## Twelve original event-filter cases

Exact clean `1b3dfb9795358b81c68be331be911c248a19a3ae` changed only the five
fixture paths from the preceding original-A pin. I independently fetched all
eight assets. The actual runtime, mod, classic IIFE and upstream retained the
prior immutable hashes. Served runner
`534ca536d821153819071846d369f1bc34f082d02a29118ca918a77b3548e109`, cases
`ebd6f941dcf670be828a1be13890e1ab7dbfca82ce9bf8d110610f988294a487`.
Real HTTP links reloaded the full concrete 3/5 module URLs and included the
new original filter group. Global bundle
`8c8cd1f22a4dafe30848fd7f02ef33d74faf48d38f37d56c3381c145a51e14ec`,
ESM `416ac612e1c963370047f83673c1dc3733b06c53bc17c9d96419f7aefb94bed5`.

All36 real `s04-orig-b-{upstream,esm,global}-01` keys independently started
at zero/null. I clicked Run once per exact mode in-app. Each authored runner
performed six programmatic DOM clicks and eighteen genuine Event dispatches.
All three modes displayed Complete and passed **152/152**, with identical
full assertion vectors. Total456 observed assertions, including the actual
13 rejected and 11 accepted stages in each mode. All rejected stages kept
`Not Called` and zero synchronous `htmx:trigger`/configRequest and wire count.
All accepted stages rendered `Called!`, with one actual event of each kind
from the tested owner and one real GET. The original stage distinctions are
as follows.

| Pinned declarations | Recorded DOM and filter behavior |
| --- | --- |
| 331/342 | Original unmatched FORM click rejected in both controls. Missing foo remained `Not Called`, and event foo=true rendered `Called!`. |
| 354/368/381/394 | Same actual Event reused after field, class or ID mutation. Compound foo/bar, class add, ID change to foo and disabled-class removal distinguish actual rejection from acceptance. |
| 408/429/449 | Real global function false→true, global object's false→true property and absent→truthy window variable had their own observations. |
| 499/528 | Original unmatched FORM click stayed at zero. Empty and nested-bracket filters subsequently accepted their genuine Event. |
| 1183 | Real FORM click rejected before class bar and accepted after, through the original `this` expression. |

Independent final endpoint reads confirmed 36 real receiver keys, 33 GETs
with `HX-Request: true`, all three331 controls empty/null, and real
`HX-Target: foo` and `HX-Trigger: foo` for all three381 requests. No other keys
or product requests were needed by these three Runs. Raw `orig-b-post-*.json`
records reside in the root gate directory. Existing actual481/510 error body
evidence and unexecuted method-specific API09 obligations remain separate.
Source/output/server lease returned after these reads.

Independent exact no-dist `make test-suite` passed 1,662 tests and 76 steps,
exit0. Canonical `make check` passed those, 482 doc tests, build and lint,
exit0. The checkout stayed clean at the pin. The two logs have prefix
`s04-1b3dfb97-` in the root gate directory.

## Final selector, consume and disinherit browser results

The first committed fixture/documentation pin `8c2f557a01ec3eea1130afedd3440a1e08627427`
was built, linked and checked before browser use. Review found that selector
case1196's draft wrapper placed `other` before `outer`, reversing the original
order and weakening its backward lookup discriminator. The follow-up source pin
`8015ca734ecbdfa50f33d17c2c05186b6cf95a9b` moves one fixture binding to preserve
`outer` then `other`. I inspected the exact one-line move. No browser run used
`8c2f557a`. All package inputs, including its revised README, are identical.

On clean final `8015ca73`, all eight real served assets matched the frozen
handoff. Runner `40ff253ffc12eaabd136ca651de443d2855890ab3ddbd94125f42300b11f25cf`,
cases `b14719c9b2470375c143849aa11cafefa10cfce14e80812a582d03104febf07c`.
All concrete real modules were freshly fetched and linked with no externals.
The three-module global bundle was
`2271ca68b1e51359fd44c007bf6d25c9dd901cf1af8870dafae035a92019cc1f`,
the five-module ESM bundle
`b6ba6e341631a4e6e37b8605bd5a741aafaf7eea8f6cc42dd6efa3103b99ac7e`.
Each included the actual new disinherit assertion. Upstream/runtime/mod/classic
package bytes matched their prior reviewed hashes. I directly checked all 51
fresh mode-qualified case keys as zero/null before browser use.

I made six native Run clicks, one for each of the selector/consume and
disinherit pages in upstream, ESM and classic modes. Per mode the selector
runner authored 20 programmatic clicks and two genuine Event dispatches. The
disinherit runner authored one programmatic child click. Each group had
identical full check vectors in all three modes.

| Group | Raw result per mode | Scope |
| --- | --- | --- |
| Selectors and consume | Failed 122/126 | Four initial DOM checks for declaration721 have the same wrong fixture expectation. Every other check passed. |
| Disinherit84 | Complete 12/12 | The child retained `target`, displayed `unique-snowflake`, and the real parent `keyup` route remained unused. The isolated wrapper had exactly two `snowflake` occurrences. |

The four raw IDs are `TR04-source-assertion-target-721-` followed by
`body-target-negative-initial-dom`, `owner-target-negative-initial-dom`,
`wrong-child-target-negative-initial-dom` and `accepted-target-initial-dom`.
Each executed and failed with actual `Requests: 0`, expected `Not Called`.
Pinned upstream `hx-trigger.js:721–753` explicitly seeds and asserts
`Requests: 0`; the runner at `8015ca73` seeds the same text at line2885 but
passes `Not Called` to the four before-action checks at 2900/2903/2906/2909.
All three negative actions in every mode had synchronous request attempts0,
receiver0 and retained `Requests: 0`. The fourth action reached real count1
and `Requests: 1`. The strict oracle failures remain in the raw outcome.
These checks isolate erroneous fixture expectation strings. The observed
upstream behavior and actual packaged modes agree with each other and with the
pinned source on the initial text and target-selection sequence.

The route checks included actual `Requests: 0`→1 for isolated ID, body,
document, window, closest, find, selectorless next and selectorless previous.
Both684 and701 reached 0→1→2; 701 kept the listened-on adjacent anchor as the
actual update target after the previous button and its own click. The consumed
child755 had actual `parentElement` identity and `innerText` `bar` before the
separate live-parent control, with parent route count0 at that checkpoint.
Corrected1196 registered both owners on one input click, then both original
`Unclicked.` targets became `Clicked!`. Case1225's competing anchor left
`Not Called`, then its matching descendant rendered `Called`.

Independent postflight read all 51 exact receiver keys. The 15 selector keys
had 18 real GETs per mode, and the two inheritance keys had one GET and one
empty/null record per mode. Total57 GETs across the six actual runs, with
`HX-Request: true` and the correct paths and identities. The three shared1196
histories each independently recorded `second` and `other` as both owner and
target on one same case URL. D84 had `HX-Trigger: bx1` and `HX-Target: target`.
The real response bodies and increments matched the interpreted source
observations. Raw `orig-cd-post-*.json` and `orig-cd-css-history-*.json` are in
the root gate directory. I returned the frozen C/D server lease after reads.

Standalone exact `make test-suite` began with no staged dist and passed 1,662
tests/76 steps, exit0. Canonical exact `make check` passed those plus 482 docs,
build and lint, exit0. Both left the isolated `8015ca73` checkout clean. Logs
in the root gate directory use `s04-8015ca73-`. Earlier `8c2f557a` gates
also passed with independent logs and its pre-CUA scope kept separate.

I independently archived exact final source into
`/private/tmp/lykn-p09-s04-final-8015.flqIek`. The audited native CLI ran real
`lykn build` and `lykn dist`, both exit0 for all four workspace packages.
The actual htmx stage contained `mod`, `runtime`, `browser` JS and declarations,
the generated package manifests, README, license, and normal build stamp.
Compared with the clean `8c2f557a` archive stage, only the time-valued build
stamp differed. The README SHA256 is
`cf11db92048d8543ee205c80760acc3833812dff1537d0ca397da99c0c513217`.
There were no fixture files in the package. In a fresh workspace using a copy
of the actual stage and its generated manifest, the pinned native CLI compiled
the existing Lykn bare-name consumer. Deno ran it with no remote resolution and
printed `generated-manifest-consumer:pass`. The actual graph contained its
entry and only the staged `mod.js` and `runtime.js`. The real no-import control
printed `no-import:pass` and its graph contained only its entry. The genuine
actual staged browser adapter linked two modules to the expected classic IIFE
`34450eebf97648ca7179bc0a9c2d3c8da2036049bfdf01e7d5deb6f9453cd14f`.
This verification retains the selector fixture's twelve raw failed comparisons
separately from the exact stock and package gates.

## Recovered native descendant action for parameters185

During final review I recovered the actual in-app action arguments for exact
`259162ea4e6d977915a9115b6a95d676244ba047`, `s04-259162ea-p02`. The retained
tool calls at UTC22:31:11.446 (upstream continuation) and UTC22:31:30.262
(ESM/classic loop) each use the exact leaf-text locator
`getByText('Native nested submit control', {exact:true}).click()`.
The exact compiled fixture source at `runner.lykn:756–759` assigns that sole
text to `span#arc03-native-nested-submit-span` and appends it inside the submit
button. This identifies the recorded descendant action. The existing browser
receipt separately establishes the resulting trusted SubmitEvent, submitter,
default prevention and real POST body. The action trace does not contain a
separate click `event.target` field. The pinned parameters185 private
`getInputValues` call and exact method-specific value assertion remain S09;
the actual request adaptation is recorded at its own boundary.

## Iteration08 selector-only replay and exact final gates

The approved four-string change is `b9f0b7187d812823d6b4158810633f4ebb7a9851`.
I independently inspected the source diff from `8015ca73` and found only the
four expected arguments at runner lines2900/2903/2906/2909. The actual emitted
diff has exactly those four strings and no other changes. My independent
pinned native compile produced
`/private/tmp/lykn-p09-a03-gate.ssmkTR/s04-b9f0b718-runner-independent.js`,
SHA256 `3ee1a22a7b496c4dc40a46182d7d2a840edef5cbbd3231d6bd0717ff23374e31`.
It matched the HTTP-served runner byte for byte. I independently compared the
seven other served assets to the retained `8015ca73` assets and all matched.
CC preserved early stale ignored-file and route preflight observations. No
browser action ran at that stage. Both current complete HTTP graphs fetched
all exact module URLs and included the corrected assertion. Global bundle
SHA256 `f59389d3b933a0d97d95664f09efe6ccd6b1757153b23f0c95c7eff20583cdc5`,
ESM `d27e4bc6b174e4a13d9c6e8dc1328b7a75df8f7a5326ef508416ca46dee01ffd`.

I directly checked all45 fresh keys for `s04-c08-{upstream,esm,global}`.
Each started at count0 with null request. In-app I made one native Run per
mode on the original C group only. Each run authored 20 programmatic DOM
clicks and two real Event dispatches. All three runs displayed Complete and
passed **126/126**, with identical recorded vectors, for 378 passing executed
observations. Case721's formerly failed initial DOM observations before the
body, owner, wrong child and accepted child actions each recorded actual and
expected `Requests: 0`. The original request counts and resulting target text
were preserved. I did not rerun D or any other group. The earlier raw C
122/126 runs and case111 diagnostics remain at their own pins.

Independent readback of the 45 real keys found exactly 18 GETs per mode,
54 total, with the correct cases, mode/run paths, empty bodies and
`HX-Request: true`. Each original shared CSS case's real history contained
owners and targets `second` and `other` on the same exact per-mode URL.
The 45 count snapshots and three histories are retained as
`c08-post-*.json` and `c08-shared-history-*.json` in the root gate directory.
I released the frozen fixture to CC for shutdown after the direct reads.

Exact `b9f0b718` standalone `make test-suite` began without staged dist and
passed 1,662 tests and 76 steps, exit0. Exact `make check` passed those, 482
documentation tests, build and lint, exit0. The detached checkout stayed
clean. Logs are under prefix `s04-b9f0b718-` in the root gate directory.
The exact runner-only diff and unchanged emitted D code/package inputs preserve
the independent D and package evidence from `8015ca73`.
