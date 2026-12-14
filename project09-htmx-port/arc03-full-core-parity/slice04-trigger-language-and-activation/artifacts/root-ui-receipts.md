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
