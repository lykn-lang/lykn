# Slice 11 independent execution receipts

## Initial timed runtime source, stock gates and actual stage

Source `c9ccdb5168e410aa0fbfa2757dfa6dae1dc451fc` was the first immutable timed
candidate on the assigned Project09 Arc03 source branch. Its delta from the
accepted ordinary-trigger source `b9f0b718` is `lib/htmx/runtime.lykn` and the
source package README. No browser execution had occurred at this checkpoint.

I ran standalone `make test-suite` from an exact detached source checkout
with `target/lykn/dist` initially absent. It passed 1,662 tests and 76 steps,
exit0. Canonical `make check` then passed the same suite plus482 documentation
tests, build and lint, exit0. The checkout was clean. The two logs in the root
gate directory are `s11-c9ccdb51-no-dist-test-suite.log` and
`s11-c9ccdb51-make-check.log`.

I independently archived exact c9 into
`/private/tmp/lykn-p09-s11-c9-package.Jjv8Jn` and ran the audited native Lykn
real `build` and `dist` recipes. Both exited0 for all four workspace packages.
The actual htmx stage contained the three emitted JS entry/runtime files,
their declaration files, both manifests, the project README, license, and
build stamp. Native dist copies the repository root README to the stage,
which is byte-distinct from the edited `lib/htmx/README.md` source guide.

Using the actual generated manifest and package in a fresh workspace, the
existing Lykn bare-name consumer compiled and ran with the pinned Deno2.9.6
using `--no-remote`. It printed `generated-manifest-consumer:pass`. Its actual
module graph contained only the consumer entry plus staged mod and runtime.
The real no-import control alone printed `no-import:pass`; its graph contained
only its entry. No fixture was staged in the package.

The staged runtime SHA256 was
`573a334699f0b3566af55578033e36a62596999d617f1b533d160ac4260b8f86`.
The genuine IIFE from the staged browser adapter linked two native modules and
had SHA256 `75ca7658821f3d83da0f4319431f43be79ed2fd33ffd3be90e1ab00bb1226c60`.
The exact staged mod, raw browser adapter and generated Deno manifest retained
their previously recorded hashes. These are isolated build, package and
cold-import observations. No timed behavior or TT row is accepted by them.

## First timed fixture preflight

The first fixture-only pin `56b6e4fba74d65734d0996fa944a3fd6f911c556` after
the upstream load filter literals were restored produced an actually served
`runner.js` with a syntax error at 248:33. The two branch-local resets
emitted a `value = if (…)` statement in an expression context. Both live
driver module graphs were blocked before any in-app action.

The corrected fixture pin `111b5078dfb1ce1e3e81f89c841f72ae93a0038f` uses
ordinary statement branches for those two resets. After a fresh build and
owned server refresh I independently fetched nine served assets, all HTTP
200. Eight were byte-identical to the previous server response and the
served `runner.js` changed to SHA256
`6b9867cb084e3d1a7e393e3139ec0e5d8551792c25d48ef26d985e3d61318ea5`.
The refreshed, actual loopback driver graphs linked using Deno 2.9.6 with
explicit concrete reload URLs and bounded import origin. The ESM graph
contained five modules, the global driver graph three and the independent
observer graph one. All three link commands exited 0. Served runtime and
classic IIFE hashes matched the independent actual-stage build above.

## First timed in-app batch, exact `111b5078`

The fixture was clean at `111b5078dfb1ce1e3e81f89c841f72ae93a0038f`, serving
the unchanged staged product from `c9ccdb51`. The owned Deno PID 78572
(command session 75260) alone listened on 127.0.0.1:8118 through the tested
phase. Before navigating, direct read-only receiver checks found zero count
and an empty history for all 28 keys in each of three fresh runs, 84 keys
total. I navigated the same in-app tab sequentially to `mode=upstream`,
`mode=esm`, and `mode=global`, using `run=s11-111b-<mode>`.

Each run started with two genuine in-app clicks on the separate native delay
and throttle controls. Both displayed `Requests: 1`. I then used one genuine
click on `Run timed trigger cases` and waited for the terminal `Partial batch
complete` UI cue. All 18 assertions passed in each mode, with identical
ordered case, actual, expected, executed and pass fields. All three ordered
actual vectors were `[true,true,true,true,true,true,true,1,true,true,2,true,1,true,true,2,4,4]`.

| Case | Passed per mode | Actual receiver GETs per mode |
| --- | ---: | ---: |
| Load true 996 | 1/1 | 1 |
| Load false 1004 | 1/1 | 0 |
| Load then click 271 | 2/2 | 2 |
| Load then consumed click 1343 | 2/2 | 2 |
| Positive throttle 770 | 5/5 | 2 |
| Positive delay 839 | 5/5 | 2 |
| Zero throttle 808 | 1/1 | 4 |
| Zero delay 874 | 1/1 | 4 |

The trusted-click sequence in each native log was `native-delay-100`,
`native-throttle-100`, `run-cases`. The program used 21 DOM click calls per
mode, and each document bubbling observer captured 20 untrusted clicks.
The trailing-space `click consume` call is accounted for by the source action,
its request and its rendered response, with no corresponding bubbled click.
The browser action itself was never substituted with console event injection.

| Mode | Delay click to trigger (ms) | Leading throttle trigger and document click gap (ms) | Native GETs | Browser checks |
| --- | ---: | ---: | ---: | ---: |
| Pinned upstream | 100.20 | 0.20 | 2 | 18/18 |
| Actual staged ESM | 100.60 | 0.30 | 2 | 18/18 |
| Genuine classic IIFE | 100.40 | 0.20 | 2 | 18/18 |

Each observed native click was trusted and not default-prevented at the
document observer. Both controls emitted an actual `htmx:trigger` and
`htmx:configRequest` with the underlying `click`, followed by actual 200
`htmx:afterRequest`. The throttle trigger preceded observation of that same
click at the document bubble phase. These are the native 100 ms adaptation;
original positive 10 ms bursts have their own 10 automated checks above.

The retained browser trace also shows the positive throttle's second
terminal rendered marker. All entries below are real `htmx:afterSwap`
observations from the original run on target `throttle` and status 200.
The rightmost column records the original 10 ms positive delay's same-task
click timestamp and first htmx trigger timestamp. Times are raw browser
`performance.now` milliseconds. No follow-up interaction or run was needed.

| Mode | `Requests: 1` | `Requests: 2` | Delay input → delayed delivery |
| --- | ---: | ---: | --- |
| Pinned upstream | 10148 | 10201.39999961853 | 10201.60000038147 → 10212.29999923706 |
| Actual staged ESM | 647.6000003814697 | 701.5 | 701.5 → 711.8999996185303 |
| Genuine classic IIFE | 648.1000003814697 | 701.7999992370605 | 701.8999996185303 → 712.5 |

Reading the same stored trace resolves additional original scalar assertions.
The positive 996 subject had `Load Me!` at `htmx:afterProcessNode` and at
the actual 200 `htmx:beforeSwap`, then `Loaded!` at `htmx:afterSwap` in all
modes. The negative 1004 subject had `Load Me!` at `htmx:afterProcessNode`,
no swap events, zero requests and the final observed `Load Me!` marker in
all modes. The full observed swap sequences below matched in all three modes.
Each swap event in this table has status 200. Numbers stand for the literal
`Requests: <number>` marker, and empty means literal empty text.

| Cases | Ordered beforeSwap text | Ordered afterSwap text |
| --- | --- | --- |
| 271 and 1343 | 0, 1 | 1, 2 |
| 770 and 839 | empty, 1 | 1, 2 |
| 808 and 874 | empty, 1, 2, 3 | 1, 2, 3, 4 |

The actual initial `htmx:configRequest` for 996, 271 and 1343 had undefined
`triggeringEvent` in all three modes. The second config event for each
two-request load/click subject had `triggeringEvent.type` equal to `click`.
All six poll config events per mode also had undefined `triggeringEvent`.

After all terminal cues I independently read all 84 real receiver histories.
Each row had its expected mode, run and key, contiguous sequence and numeric
origin timestamp. Every request was GET, empty body. Each mode had 17
automated-case requests, two native-control requests, six poll requests
with origin statuses `[200,200,200,200,200,286]`, and one incidental fixed
revealed 1080 request with 200. All other keys had zero terminal counts.
This is 78 GETs total. `s11-111b-zero/` and `s11-111b-terminal/` in the root
scratch receipt directory hold all individual actual receiver responses.

The 18 emitted pending rows remain open in this batch, including poll 245
cancellation/no-swap behavior, fixed reveal and the remainder of the viewport,
inserted load and API/wildcard follow-through. Poll source status and the
incidental fixed GET have their raw evidence above. This is partial native
execution, with full timed-slice review and an exact final gate still pending.

I ran independent stock gates on the exact clean `111b5078` test pin after
completing this batch. The first sandboxed standalone run found 1,647 passes,
76 steps and 15 failures. Those Rust-backed compiler cases all hit the same
subprocess I/O permission error. The preserved log is
`s11-111b5078-no-dist-test-suite.log`. With the established native subprocess
permissions, the real `target/lykn/dist`-absent standalone suite passed all
1,662 tests and 76 steps. Canonical `make check` then passed its build, lint
and test stages, including 482 documentation tests. Both exited 0 and
the exact checkout remained clean. The passing logs are
`s11-111b5078-no-dist-test-suite-native.log` and `s11-111b5078-make-check.log`.

## Ordinary, wildcard and disabled-control retention

While the later S11 fixture was being authored, I used the isolated detached
exact `111b5078` checkout. The previously accepted `examples/htmx/arc03-trigger`
and `examples/htmx/arc03-config` fixture source directories had zero diff
against `b9f0b718`. Both were freshly compiled with audited native Lykn419ea3e2
into ignored target paths, exit 0 with the fixture compiler's unused-binding
warnings. The actual staged runtime and genuine staged IIFE had the same c9
hashes documented above. Both served upstream files matched pinned minified
SHA256 `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`.

Both loopback-only Deno servers were isolated from the S11 writer's listener.
The trigger server on 8121 was PID 1299 (session 8013) and config server on
8122 PID 1368 (session 97126). I independently fetched all 15 selected served
assets with actual 200 responses and compared both served runtime, IIFE and
upstream byte pairs. Fresh complete HTTP links exited 0 for five and three
modules of the ordinary ESM and global driver graphs, and three, one and one
of the config ESM, global driver and separate observer graphs. Every concrete
URL was explicitly reloaded. All 63 selected initial receiver keys had
zero count and null request before the in-app navigations.

Each ordinary group had one genuine native Run per mode. The unchanged
fixture then supplied its real programmatic DOM clicks and events:

| Retained set | Passed per mode | Distinct native Runs total | Actual GETs per mode |
| --- | ---: | ---: | ---: |
| Ordinary A | 39/39 | 3 | 6 |
| Original event filters B | 152/152 | 3 | 11 |
| Original `click changed` 20 | 13/13 | 3 | 1 |

Pinned upstream, actual staged ESM and genuine classic each reached
`Complete` for all three groups. Ordered actual, expected, executed and pass
vectors agreed across modes. The 612 executed assertions include default
ordinary click, real FORM and data-hx FORM clicks, naked click, once and
multi-once, 12 filter bodies and the selected `click changed` subject. The
independent live receiver read found 54 ordinary GETs and no request on any
`assertion-trigger-1130` or `assertion-filter-331` key.

The selected S03 config controls ran in the same three transports against
that staged product. A genuine native click on the wildcard parameter control
produced exactly one actual POST whose exact `foo=bar` body was echoed in the
real target. Two genuine clicks per dynamic own-disable page produced one GET
and one wildcard increment, with the first response rendered. After the
actual product lifecycle handler installed `hx-disable` between clicks,
the second click left both receiver count and wildcard increment at one.
Both candidate traces recorded actual `htmx:beforeCleanupElement` for
`run-response`; the bounded click outcomes matched the reference.

Receiver postflight reconciled all 63 keys and independent method, count,
HX-Request and config owner/target checks. Including three config GETs and
three wildcard POSTs, there were 60 actual requests. The raw initial and
terminal counter JSON, served bodies and module-link logs are retained under
`/private/tmp/lykn-p09-a03-gate.ssmkTR/s11-regression/`. This is selected
retention against the c9 product. It does not repeat the complete S03/S04
matrix or execute S11's new load/revealed wildcard and viewport cases.

## Lifecycle fixture preflight at `9919ee02`

I verified exact clean `9919ee02d1eec0e5ebfca0422ac71608795608bd` with
`git diff --check` and a five-file fixture-only delta from `111b5078`.
Product and retained S03/S04 fixtures were byte-identical across the delta.
On owned fresh 8118 Deno PID 12090 (session 27830), I independently fetched
nine actual HTTP 200 assets and byte-compared each to the fixture or the
independent stage and upstream sources. Served runner SHA256 was
`e481f6a5086ec4025463ee9cdf860136d1318866fc6cde5d7c68de0dd5a4801c`.
Fresh actual Deno 2.9.6 HTTP links exited 0 with five, three and one modules
for the ESM driver, global driver and observer respectively. Linked SHA256s
were `12d98f43d326713d5977d7dc117b4512cee5812467d03f7fd9088b70f4715a45`,
`e9f1a6b9c56cbd17b0a9806936ea1dcb6bd7bf4b35932314b0ed99dbbc5ad70a`, and
`4215be85e4ea1c1a3895c67056bcb97619c96484a2ce1b938c0db408f62616d9`.
All 31 case keys per proposed fresh mode were independently zero with empty
history before navigation. The raw artifacts are in `s11-9919/` in root
scratch. No lifecycle browser navigation or triggering action occurred at
this pin.

Independent review held the browser handoff for two substantive polling
oracle limitations. Requiring exactly six origin requests can misinterpret
legitimate prior in-flight work. Three observed no-swap arrivals alone do not
prove that a new request was initiated after the first actual 286 completed.
I rechecked the actual emitted trace and receiver code for the reported field
discrepancy. The emitted observer writes `shouldSwap` and
`requestOwnerCancelled`, and the emitted runner's bracket lookups use those
same camel-case keys. The useful correction is to assert the literal false
swap decision, preserve the canonical owner state and use causal boundary
observations. This preflight supplies no lifecycle case acceptance.

The first numbered refinement was committed at
`0bf10e9bdad935ad65aa29f2c29ab526b505c986`. Its complete scoped diff was
runner and observer only. I independently checked its nine actual 200 asset
bodies on restarted owned PID 25765. Only served runner and observer changed
compared with the recorded `9919ee02` bytes. Both product transports, upstream
and other fixture assets matched. The runner and observer digests were
`214abccd6c4019136078cea51b67312a2808dba4ebc98cf96013fc61b2cb98c0` and
`a3e996b9773d212bf310eb54e080970e7c79442752c5720df3a9bba0d50fb184`.
Actual complete driver and observer links all exited 0 and retained the
five, three and one module population. Their respective digests were
`eec816852b7dc40c4d9c53c2fa410e0e3b8afcb7763e4b4ffb73fe5b2d6b0fc4`,
`edb9a11f98a16e23976e2e656a1378f53bd8463cb0bb5c07eb6db3c3803c16eb`, and
`493a9362ce62ef0726ce854bec4c4279ad5c325b50773a88d07fe2c3cd6af815`.
The root native lease was held before navigation. The accepted-cancellation
predicate still treated every post-boundary config/send as a new poll.
Ordinals and same actual XHR identities distinguish the no-swap continuation;
queued-before work is an explicit other owner for accepted-cancellation
interpretation. These are reviewed source/asset observations, with no native
assertions run on this preliminary pin.

The additional fixture-only `a8b1b531cb91c697554f21ed4e4db08bee7a5c22`
candidate restaged on owned PID 38982. I independently read nine 200 assets;
only the runner changed, to SHA256
`595e2c79af28092a0656ebd9dd73e32b24013c59b7e75bda4d037cfb3a401d69`.
ESM five-module and global three-module actual graph links exited 0 at
`733fdd098ae73019c7b4c062cc22561d2c3e56660f6d37c42fcea513014e735e` and
`3feac6f06dcd583029ce60312f34ad833de6dbc307c053bbdde3422eaacdac2e`.
The observer graph retained its previous digest. Before in-app navigation,
review held this candidate for queue attribution and independently tracked
configuration-to-send identity. The pinned upstream and port both dispatch
the actual configuration object as configRequest detail. They retain the
same object in responseInfo.requestConfig. The port creates its XHR after
configRequest, so pre-send correlation can use the shared requestConfig
object separately from any XHR identity. No lifecycle browser action occurred
at `a8b1b531`.

## Iteration 02 upstream lifecycle observation

The immutable runner/observer-only successor was
`3d340ed56440d9afe0e15a6a28b5020ac917a7c6`, clean. Owned PID 59052 (command
session 92602) served the same seven nonchanged assets, including the actual
runtime and classic. Served runner and observer digests were
`2c07a3c3937d8f4077877b678f2ed4321f06510e7015864ec668fbfa8cf4ab00` and
`c7399ef12d40b58152a55d647fef111a0312a54a477259ae8bd79a72ffdff210`.
My first shell invocation completed the actual ESM link and stopped at its
log-display step due to an unbound shell variable. Correcting that shell
argument and rerunning gave all actual complete ESM five/global three/
observer one module links, exit 0. Their respective SHA256s were
`acf2506026857d544ce630287b0c661745e92ed2034445d090746ac3706109c6`,
`77ff5ca8d61015015626ad9b963f42f5e5aea94df29661645d729f2438d2c00a`, and
`6be086434621731bd0f26dd4d094c7168d2fba704578769b122359d6e4423404`.
All 93 keys across mode and case had actual count zero and empty history
before navigation.

The independent review authorized bounded upstream-first in-app collection.
The native run ID was `s11-3d340ed5-life-upstream` with `batch=lifecycle`.
One trusted `run-lifecycle` click started the fixture. The two actual
programmatic DOM clicks targeted `naked-delay` and `inserted-load-delay`.
The browser reached `Failed` with **9 of 10** executed assertions. Three
poll245 observations, naked1144, API423, false-filter466, timeout-removal1358,
the no-swap control and wildcard136 passed. The tool handoff said 16; exact
source and browser output both emitted ten assertion rows. Eleven viewport
or intersection fixtures remained explicitly pending. The upstream failure
stopped this packet before either product transport was navigated.

The sole failure was inserted load1161. The actual receiver saw one GET200
and served the exact child load delay/hx-on body. The live DOM ended at
`Done`. Its real event trace was as follows (millisecond readings are raw
browser monotonic values rounded here to one decimal):

| Trace ordinal | Actual event | Target | Text | Time (ms) |
| ---: | --- | --- | --- | ---: |
| 55 | `htmx:beforeSwap` | `inserted-load-delay` | `Submit` | 13142.7 |
| 56 | `htmx:afterSwap` | `inserted-load-delay` | `Response` | 13142.9 |
| 57 | `htmx:afterProcessNode` | child with empty ID | `Response` | 13143.0 |
| 60 | `htmx:trigger` | child with empty ID | `Done` | 13194.6 |

The native inline handler updates the child at the event target before the
document bubble observer reads its text. The exact frozen runner expected
`Response` on the bubbling `htmx:trigger` and therefore found no matching row,
despite the visible map of the original DOM transition. Browser errors and
warnings were empty. The result preserves a real fixture-oracle failure.

In this same single upstream run, accepted-poll request configuration and
XHR ordinal 6 had actual beforeSwap 41 (literal `shouldSwap=true`,
`Requests: 5`) and afterSwap 42 (`Requests: 6`). Actual completion 43 carried
canonical owner cancellation true. Its two bounded reads were six, all
post-boundary phase arrays empty, and the six origin responses were
200,200,200,200,200,286. This is a bounded reference observation.

For the veto control, the first 286 completed at ordinal 230 (requestConfig
30 and XHR 30). A native private tick at ordinal 232 preceded configRequest
233 and beforeSend 235, with matched requestConfig ordinal 31. The latter
shared XHR ordinal 31 with beforeSwap 236 (literal false) and completion 237
(actual 286). The marker remained `No Swap`. Before cleanup the canonical
owner had no own `cancelled` key and its value type was undefined. This
establishes ordered events and matched HTTP lifecycle identity in the
observed fixture. Unique general per-tick causality retains the explicit
Slice06 queue qualification.

Direct terminal reads verified all 93 histories. The untouched ESM and classic
groups remained zero for all 62 keys. Upstream made 32 GETs and one POST,
all empty-body: six accepted-poll GETs, 21 unfiltered-control GETs with 200,
three veto-control GETs with 286, one inserted-response GET200, one API423
GET200 and one wildcard136 POST200. All other keys stayed zero. Raw bodies,
link logs and initial/terminal receiver JSON are preserved under
`/private/tmp/lykn-p09-a03-gate.ssmkTR/s11-3d34/`.

## Iteration 03 three-mode lifecycle reproduction

Clean fixture-only `e81f7be483c734815a8765ddcb8ac516917515ff` changed only
runner and observer from `3d340ed5`. Actual source-linked PID 66466/session
84053 bound only 127.0.0.1:8118. I independently fetched nine actual 200
assets, confirmed seven unchanged bytes against `3d340ed5` and compared the
compiled fixture targets. Runner SHA256
`faf8cf5258b3fb392278a288f38bddf264e8db5a8a408d1f9d1933dc1c49a776`;
observer `b673b29f091f42e28b641313992a4d66e161ffa250c1e787f8c0d6831978568f`.
Actual HTTP driver/observer module graphs linked with all concrete URL
inputs reloaded, exit 0. The five/three/one-module graph digests were
`02ece8fe520c08306bfe94579a086ef76a72f98c8d8aa1858e00310f1283de29`,
`df857c9c76aa22b08050c57ccce8a14b022ef50f706dbc17129834b2fe826c7e`, and
`208ccbc42856099ec7052832b1876f51354b5982d54420db18e57900779ea012`.

I verified 31 empty initial receiver histories for each frozen run key
`s11-e81f7be4-life-{upstream,esm,global}-01` and used one native Run click per
mode in the in-app browser, upstream first. The unchanged fixture case group
then performed two genuine programmatic DOM clicks per mode. All reached
`Load and polling batch complete`, 10 of 10 assertions each, with identical
ordered case, actual, expected, executed and pass observations. Eleven
viewport/geometry rows were explicitly pending. The native100ms controls had
their original earlier witness only and were not replayed on this page.

For case1161 all modes saw actual 200 swap into the parent, initial `Response`
on the same actual child and its later bubbled `htmx:trigger` at `Done`. The
corresponding browser trace ordinals were 56 (parent swap `Response`), 57
(child processed with parent `inserted-load-delay`, `Response`) and 60 (child
trigger with that parent, `Done`) in all three. Elapsed parent swap to
child trigger was 54.6 ms upstream, 51.4 ms ESM, 52.3 ms classic. Parent/child
identity, literal markers and the actual emitted event passed the amended
predicate. This recovers the failed oracle at `3d340ed5` while preserving its
actual earlier outcome.

Accepted poll245 ran with a real HTTP 286 and prior sequence five 200s in all
three. The actual 286 request's beforeSwap/afterSwap/completion used matched
configuration and XHR ordinal 6. Terminal text was `Requests: 6`, canonical
owner cancelled was true, and both bounded origin reads remained six. The new
config, new sends, late completions and identified in-flight completion arrays
were all empty for this accepted-poll run in each mode. The fixture keeps
independent follow-through ownership of arbitrary queuing with Slice06.

The explicit veto control preserved an absent own `cancelled` field and
actual undefined value before cleanup in each mode. Its post-286 native
tick made the following bounded observed direct-delivery chain:

| Mode | First 286 completion | Native eligible tick | Config | Send | Literal false beforeSwap | 286 completion |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Pinned upstream | 230 | 232 | 233 | 235 | 236 | 237 |
| Actual staged ESM | 223 | 225 | 226 | 228 | 229 | 230 |
| Genuine classic IIFE | 223 | 225 | 226 | 228 | 229 | 230 |

The positive nearby native private trigger was `hx:poll:trigger`, an actual
CustomEvent with its tested case's actual cached spec and owner. Upstream's
owner had own null xhr and an empty queue at that tick. The candidate owner
had no xhr/queuedRequests own keys, the known current Slice06 boundary. The
config ordinal matched the ensuing local XHR across all its send/response
phases, config ordinals 31/30/30 and XHR ordinals 31/30/30. The veto kept the
live `No Swap` marker. The original false-global case observed 21/21/20
native private callbacks with reported source and real detail/spec identity,
and its subject never sent a request. The positive unfiltered control in
that paired frame produced real 200 responses in each mode.

Direct terminal checks reconciled all 93 wire rows, including identities,
counts, methods, bodies, order and actual recorded status. Totals were as
follows, with empty body on all requests:

| Real receiver | Upstream | ESM | Classic |
| --- | ---: | ---: | ---: |
| Accepted poll GET | 6 | 6 | 6 |
| Unfiltered control GET | 21 | 20 | 20 |
| Veto control GET | 3 | 4 | 4 |
| Inserted response GET | 1 | 1 | 1 |
| API423 GET | 1 | 1 | 1 |
| Wildcard136 POST | 1 | 1 | 1 |

Every other selected key remained zero. Each mode made 32 GETs and one POST,
99 requests total. The intermediate browser veto origin snapshot recorded
three in all modes. The terminal trace explains the candidate fourth
response precisely: its actual XHR ordinal 32 was sent at event ordinal 242,
before explicit remove/process cleanup 243. It rendered no new content, with
literal-false 286 beforeSwap 244 and actual completion 245. Upstream had three
actual sends and completions before cleanup 246. Neither candidate trace
started a new request after cleanup. Raw body, graph and receiver receipts are
under `/private/tmp/lykn-p09-a03-gate.ssmkTR/s11-e81f/`. The live lease was
released to CDC after these independent reads.

### Exact-tree lifecycle successor

Several intermediate source receipts used an extra blank line between the
two required co-author trailers. After the live freeze was released, the
author made one conforming local successor on the named branch
`codex/project09-arc03-core-parity-timed-verified`, preserving the old branch
and every exact browser evidence pin. I independently verified content with
both Git tree identity and an exit-0 full `git diff`: old browser-verified
`e81f7be483c734815a8765ddcb8ac516917515ff` and clean local successor
`c8d1498937ed86102563738b4749033afcc508e6` shared full tree
`49ac78b9717681e96a73509d16aa95e58fc9b7c5`. The new commit's exact parent
is `111b5078dfb1ce1e3e81f89c841f72ae93a0038f`; only the six authorized
timed Lykn fixture paths differ. Both new trailers are contiguous. The old
branch continues to name `e81f7be4`, preserving intermediate fixture work
and evidence against its exact historical pins. Source-content evidence
applies by full Git tree identity, with no claim of a new browser run.

On the clean detached c8 successor I independently ran native standalone
`make test-suite` with the staged dist initially absent. It passed all 1,662
tests and 76 steps, exit 0. The subsequent canonical `make check` passed
build, lint and tests, including 482 documentation tests, exit 0. Both logs
are preserved as `s11-c8d14989-no-dist-test-suite.log` and
`s11-c8d14989-make-check.log` in root scratch. The detached checkout remained
clean. The original geometry packet still requires its own final exact gate.

## Three-mode revealed geometry reproduction

The revealed authoring proposal `0d737608` was never leased for native use.
The next source `c3141888d7690a59bc19b71310823ff57805214c` added actual
20 px minimum height, actual viewport rectangles and separate window reset
for the two independent offscreen witnesses. In the isolated exact c314
checkout I reproduced clean no-dist `make test-suite` with 1,662 tests and
76 steps, then canonical `make check` with build/lint/tests and 482 docs.
Both exited 0. The serving readiness check initially returned 500 for
`/classic.js` before the genuine staged IIFE was copied into the new owned
fixture output path. With the corrected staging all nine actual bytes returned
200. The actual complete ESM graph then exposed a redundant `trace` binding
in the earlier ordinary timed runner. The Deno link exited 1 and no browser
navigation took place. These two distinct preflight limitations are preserved.

Exact `efe204883913d7761b055641bec7541a1ba242de` removed only that redundant
binding. On the owned clean PID 87460/session 52799 I independently fetched
nine 200 responses and compared them with actual target artifacts. Eight
assets matched c314, including actual c9 product runtime, staged IIFE and
upstream. The changed runner SHA256 was
`3a94ba54c9c0326f56cd885351a18d381e3f2316b8e4599e8bc69c6d10bc5aec`.
All explicit actual graph links exited 0 at complete five, three and one
modules. Digests were respectively
`2bcf0a226f11be016c4b51541d3ed0aaf2bde55da66955d28ebaecb6f89ff464`,
`c87b1ac627628259346bffc67fb5e003e0d5e0797d0364023c68d3a69a6564e3`, and
`8270497acc5629ab1a3f5ff2ea3081e744f6b65eeeb41a1a245095ae800a74a0`.

I read 32 zero/empty real keys for each mode before in-app navigation,
96 total. In pinned upstream, actual staged ESM and genuine classic I used
one native Run on each `s11-efe20488-revealed-<mode>-01` with
`batch=revealed`. The fixture used two real programmatic synthetic CustomEvent
dispatches for1012 and one actual programmatic later click for1088. The rest
of the revealed events came from actual product geometry and initialization in
the browser. All three displayed `Revealed batch complete`, **7/7** executed
assertions per mode, with identical ordered case, actual, expected, executed
and pass fields. The ordered observed click/revealed/configRequest/afterSwap
projection, including the text and request-event type, also matched all modes.
Four intersection source rows were explicitly pending.

| Source case | Observations in all three modes | Independent terminal receiver |
| --- | --- | --- |
| Two owners 1012 | Independently empty targets, two actual untrusted synthetic revealed events, exact `test 1` and `test 2` | 1 GET per owner, 2 total |
| Scroll 1026 | Initially offscreen empty target, real browser scroll, actual revealed event and `test` | 1 GET |
| Deferred 1059 | Actual visible marker before process with empty target/no request, real processing, actual revealed event and `test` | 1 GET |
| Fixed 1080 | Initial `foo`, automatic visible reveal, `test 1` | 1 GET |
| Reveal/click 1088 | Initial `foo`, automatic reveal to `Requests: 1`, later actual DOM click to `Requests: 2` | 2 GET |
| Unrelated 1103 | Initial/terminal `foo`; product's real `revealed` notification does not match the declared `revealedToTheWorld` handler, and there is no configRequest | 0 |
| Wildcard 143 | Actual global marker becomes true immediately, real `revealed` request Event, then `test` | 1 POST |

Both real scroll subjects, in all three modes, began at window scrollY 0 and
`top=1064.875` with viewport height 720. Their actual post-scroll boxes were
`top=699.875`, `bottom=719.875`, measured still intersecting. The native
document trace captured eight `revealed` events per mode, two fixture
synthetic and six product-generated, including the harmless generic event
on the unrelated target. The synthetic helper adaptation and exact private
state manipulations remain explicit API09 method obligations.

I reread all 96 terminal receiver histories. Actual modes and full key
identities, contiguous record numbers, numeric timestamps, GET/POST methods,
empty bodies and 200 statuses all reconciled. Each mode submitted seven
GETs and one POST, **24 real HTTP requests** in total, with zero counts on all
other keys. Direct receiver responses, fetched bodies and actual HTTP link
logs are retained in `/private/tmp/lykn-p09-a03-gate.ssmkTR/s11-efe2/`.
The controlled browser/serving lease was released after postflight.

## Scoped original timing-window verification

CDC issued a verification-only packet for the original1144 and1026 source
timing details, with1059 supplementary, while original IO work proceeded.
I archived the exact already-browser-verified efe fixture source into an
isolated scratch tree, freshly compiled all six with the audited native
compiler and copied the actual audited c9 stage and genuine IIFE. All nine
actual served assets matched the earlier efe bodies byte-for-byte. Fresh
complete HTTP graphs linked at five/three/one modules. The owned verification
listener was PID6986/session8543 on loopback8124. I read192 actual empty keys
across the six fresh pages before any behavior action.

I ran one existing native Run per route/mode exactly once, six native Runs
total. Three lifecycle routes completed10/10 and three revealed routes
completed7/7. The complete raw DOM receipts were retained in six separate
in-app tabs during extraction. Scope-specific raw event, ordinal and time
fields together with every executed assertion vector were copied into this
receipt. The browser tool's documented file surface does not export an
arbitrary full DOM receipt to local disk. Unscoped raw DOM blobs
(51,695–197,679 bytes apiece) were kept on their respective tabs while the
timing evidence was written, with no further navigation of those tabs.

All `s11-time-lifecycle-{upstream,esm,global}-01` assertion rows had actual
and expected literal true with executed/pass true. Their ordered case vector
was poll245 three times; naked1144; inserted1161; API423; filter466;
timeout-removal1358; no-swap control; wildcard136. All
`s11-time-revealed-{upstream,esm,global}-01` rows likewise had actual and
expected literal true with executed/pass true, in the order1012,1026,1059,
1080,1088,1103,143. The prior pending sets stayed the same in each route.

The 1144 subject had no beforeRequest, configRequest, beforeSend or receiver
entry; all three raw scoped events had `Submit` text and were untrusted
(the fixture action was a real DOM click). Times in milliseconds were:

| Ordinal | Event | Upstream | ESM | Classic |
| ---: | --- | ---: | ---: | ---: |
| 46 | `htmx:afterProcessNode` | 334.3000011444092 | 338.6000003814697 | 321.4000015258789 |
| 47 | `click` | 334.5 | 338.70000076293945 | 321.6000003814697 |
| 48 | `htmx:trigger` | 346.3000011444092 | 351.5 | 332.6000003814697 |

| Owner | Ordinal | Event | Upstream | ESM | Classic |
| --- | ---: | --- | ---: | ---: | ---: |
| 1026 | 23 | `htmx:afterProcessNode` | 113.70000076293945 | 103.5 | 108.89999961853027 |
| 1026 | 24 | `htmx:trigger` | 308.3999996185303 | 299.70000076293945 | 303.20000076293945 |
| 1026 | 25 | `htmx:configRequest` | 308.5 | 299.70000076293945 | 303.29999923706055 |
| 1026 | 26 | `htmx:beforeRequest` | 308.5 | 299.8000011444092 | 303.29999923706055 |
| 1026 | 27 | `htmx:beforeSend` | 308.70000076293945 | 299.8000011444092 | 303.29999923706055 |
| 1026 | 28 | `revealed` | 308.70000076293945 | 299.8000011444092 | 303.3999996185303 |
| 1026 | 29 | `htmx:beforeSwap` | 309.5 | 300.70000076293945 | 304.20000076293945 |
| 1026 | 30 | `htmx:afterSwap` | 309.70000076293945 | 300.8000011444092 | 304.29999923706055 |
| 1026 | 31 | `htmx:afterRequest` | 309.70000076293945 | 300.8000011444092 | 304.29999923706055 |
| 1026 | 32 | `htmx:afterOnLoad` | 309.70000076293945 | 300.8000011444092 | 304.29999923706055 |
| 1059 | 33 | `htmx:trigger` | 523.0 | 516.2000007629395 | 521.6000003814697 |
| 1059 | 34 | `htmx:configRequest` | 523.1000003814697 | 516.2000007629395 | 521.7000007629395 |
| 1059 | 35 | `htmx:beforeRequest` | 523.1000003814697 | 516.3000011444092 | 521.7000007629395 |
| 1059 | 36 | `htmx:beforeSend` | 523.2000007629395 | 516.3000011444092 | 521.7000007629395 |
| 1059 | 37 | `revealed` | 523.3000011444092 | 516.3000011444092 | 521.7000007629395 |
| 1059 | 38 | `htmx:afterProcessNode` | 523.3000011444092 | 516.3000011444092 | 521.7000007629395 |
| 1059 | 39 | `htmx:beforeSwap` | 524.5 | 517.3000011444092 | 522.8999996185303 |
| 1059 | 40 | `htmx:afterSwap` | 524.7000007629395 | 517.4000015258789 | 523.1000003814697 |
| 1059 | 41 | `htmx:afterRequest` | 524.7000007629395 | 517.4000015258789 | 523.1000003814697 |
| 1059 | 42 | `htmx:afterOnLoad` | 524.7000007629395 | 517.4000015258789 | 523.1000003814697 |

For each mode the phase projections also agreed on these exact values:
1026 request configuration ordinal3, XHR ordinal3 on request/send/swap and
completion;1059 ordinal4 for both at those respective phases. Both
configRequest events have triggeringEvent type `revealed`. BeforeRequest and
beforeSend carry XHR status0 and the response phases status200. The pre-swap
text is empty; afterSwap through afterOnLoad shows literal `test`. All the
scoped reveal events in these traces are untrusted product events.

1144 click-to-real-trigger elapsed 11.80000114440918 / 12.799999237060547 /
11.0 ms, under the original50ms in upstream/ESM/classic order. Because the
1026 fixture called real scroll after process, the afterProcess→afterSwap
readings 196.0 / 197.30000114440918 / 195.39999961853027 ms are upper bounds
on actual scroll-to-render time, each under the original250ms. The1059
genuine-uninitialized adaptation's post-process→swap supplementary readings
were 1.3999996185302734 / 1.1000003814697266 / 1.3999996185302734 ms. Its
original fixed 250ms setup and private method mutation remain separate.

Direct postflight reconciled all192 actual receiver keys, with expected
mode/case, methods, sequence, empty bodies and observed timestamps. The
three lifecycle routes total99 requests and three revealed routes total24.
In particular 1144 wire remained zero and 1026/1059 each recorded exactly
one 200 GET for every mode. Full wire snapshots are under
`/private/tmp/lykn-p09-a03-gate.ssmkTR/s11-literality/actual/`.

## Native intersection reference and outstanding threshold finding

Clean source `b1e5f50a2c79ecb6c781f4e36a0ddd88be6aa929` was the exact
intersection packet, after a pre-native property-read fix for the numerical
array length in `f7978e78`. Only the six authorized timed fixture paths
differed from efe. I independently ran exact absent-dist `make test-suite`
with 1,662 tests and 76 steps, then canonical `make check` including 482
docs, build and lint. Both exited 0, exact tree stayed clean, and logs were
`s11-b1e5f50a-no-dist-test-suite.log` and `s11-b1e5f50a-make-check.log`.
The product/package inputs remain identical to the independently verified c9
stage, and this repository gate gives no new package-consumer behavior credit.

On owned Deno PID 7222/session 9737 I independently verified nine actual 200
assets against fresh fixture targets and unchanged product/upstream bodies.
Served runner SHA256 was
`5126202627b2cd7753936c0221dc2547efa95c0885557e8f97c21df0e7e12429`;
observer `f736a4f0ce063347db944e4e53d44962b07ff19d22ef71169885a02ef9dbd1e2`.
The actual HTTP complete ESM five, global three and observer one graph
links exited 0 at
`265805f1aba4ea2ad9474c7eacbb51b26b6fc57f4473585c64df84c9f2b73e3f`,
`c15007936acd31e5c5c504c521e3f86bedcaa60b15b1fefc5bee861540ce63cc` and
`b9ddff3a1f3c5f9463f06579eb02b32997fa1ef83b9b372313a9a31e7e4cdb85`.
All 108 receiver keys across three proposed modes were zero and empty
before navigation.

The only in-app run was frozen upstream `s11-b1e5f50a-intersection-upstream-01`
with `batch=intersection`, one native `Run intersection witnesses`. It
displayed `Failed`. **7 of 8** actual assertions passed. All four original
source cases and three added root/threshold controls passed. The expected
grounded result differed on one added threshold0.5 discriminator. Candidate
ESM and classic pages remained unvisited. Chrome identified itself as
Chrome/158.0.0.0. The source1042 HeadlessChrome condition was false, and its
actual supported in-app adaptation delivered `test` through native IO.

| Row | Actual result |
| --- | --- |
| 1042 native scroll adaptation | 1 actual GET, 200, `test`; actual config event `intersect` |
| 1240 original valid unmatched root | No syntax error or request and `Not Called` |
| 1256 original valid threshold | No syntax error or request and `Not Called` |
| 1272 invalid modifier | Three genuine syntax events at ordinals14–16, source absent/undefined (strictly unequal to null), zero requests and `Not Called` |
| Valid sibling nonancestor root | Actual on-screen overlap, root.contains(target)=false, passive native ratio0/isIntersecting=false, zero requests |
| Paired default root | Actual on-screen subject, passive native ratio1/isIntersecting=true, one 200 GET and `Requests: 1` |
| Nested root threshold0.5 | Initial clipped and then full entry works, only one 200 GET. Frozen runner did not find a positive-ratio below-half entry with isIntersecting=true. Assertion failed with undefined actual value. |
| Nested root threshold0 | Initial clipped passive0/false, full1/true and one GET; after 25% geometry, passive count remains two, receiver count remains one |

The paired nested threshold half and zero roots had actual top40/bottom240,
scroll height820/client height200 and measured offsets0→220→295. Both
targets began top260/bottom360, moved to top40/bottom140 at full exposure and
then top−35/bottom65 under the fixed root, for a 25 px visible slice of their
100 px height. Both full passive native entries reported ratio1 and
isIntersecting true. Threshold0.5's actual full hit produced one config/send/
200/swap (`Requests: 1`, configuration/XHR ordinal3). The frozen receipt
retained no selected `quarterEntry`, and did not serialize the entire raw half
observer array. This leaves the exact below-half native flag and entry
sequence unobserved in this run. There were three expected syntax logs from
1272 and no other reported error or warning. The syntax trace preserved source
presence/type; the actual `detail.error`/`detail.token` text fields were not
serialized in this pin.

The W3C issue records a Chromium implementation in which a target can have
positive geometric overlap below a nonzero threshold while native
`isIntersecting` is false. A primary web-platform test explicitly asserts
that flag with a positive below-threshold ratio. This is consistent with the
upstream htmx trace, since its native callback dispatches only when the flag
is true. It is a source-supported explanation to check with the unfiltered
raw entries, not a claim of a locally captured flag or proof that our runtime
differs from upstream. [W3C issue432](https://github.com/w3c/IntersectionObserver/issues/432),
[Web Platform Tests](https://chromium.googlesource.com/external/w3c/web-platform-tests/%2B/1dd9ba85f0856e8f3dfcb40e59f5e4edb8142d8d/intersection-observer/isIntersecting-threshold.html).

All 108 direct terminal keys were reconciled. Four upstream GET200 responses
with empty body were recorded, one each on1042, the default-root control,
threshold0.5 and threshold0. Every other upstream case remained zero and all
72 unvisited candidate keys stayed zero. Evidence lives under
`/private/tmp/lykn-p09-a03-gate.ssmkTR/s11-b1e5/`. The serving lease was released
after postflight. No native candidate pass, scope waiver, or timed-slice
closure follows from this reference-only packet.

## Approved native threshold follow-through

The Operator authorized one fixture-only pass, recorded before edits at
planning `ba1163a5`. The clean candidate is
`eb1d2dddb8130103ff2c6f62331540eb06f90020`, directly on b1e5. I verified
the two adjacent attribution trailers, `git diff --check`, and an exact
changed-path list of `examples/htmx/arc03-timed/runner.lykn` and
`examples/htmx/arc03-timed/observer.lykn`. Everything outside the timed fixture
directory is identical to product c9. The pinned compiler is 419ea3e2 and
the real Deno is 2.9.6. My exact detached clone started without generated
`target/lykn/dist`. Its `make test-suite` exited 0 with 1,662 tests and 76
steps. `make check` exited 0 with build, lint, the full tests and 482 docs.
The two `s11-eb1d2ddd-{no-dist-test-suite,make-check}.log` files preserve
those exits and counts. The detached and task source states stayed clean.

On owned Deno PID 1387/session 6615 at `127.0.0.1:8118`, I fetched all nine
served assets with HTTP 200 and checked the compiled fixtures, the exact c9
stage and pinned upstream bytes. Only runner and observer differed from the
previous packet. All nine re-read identically after the runs. These are the
SHA256 values for the two updated assets and three complete concrete-reloaded
HTTP graph links. Actual Deno linking exited 0 in each graph.

| Asset or graph | Modules | SHA256 |
| --- | ---: | --- |
| Runner | | `4e5e35a114153d13391eb22d6ba3f2a2cc610d3a376e47493e5e2b3823920912` |
| Observer | | `69d8dd38233f97d0c0d36f61052b6980475aae5e96dd66a4aa6d373cad64a040` |
| ESM | 5 | `1563ae99a6809b8b36a7df6804898c0a1738d293c6c69f594c8455c38d3a204e` |
| Global driver | 3 | `175e3f02c968e03306da19070bf1016ebd6f6254c5095f09da9e80dcad7b8c75` |
| Passive observer | 1 | `8fc677c193fa5ed03c22b81e75f38a93e1678dc2bc8703cee124da9be86022da` |

I preflighted all 108 zero receiver keys before navigating. Upstream ran
first and passed 9/9. ESM and classic then each passed 9/9 on the same bytes.
Each mode displayed `Intersection batch complete`, nine executed true
predicates and no pending intersection rows. Each run used precisely one
trusted native `Run intersection witnesses` click at trace ordinal 2, with
`batch=intersection` and `s11-eb1d2ddd-intersection-{upstream,esm,global}-01`.
The observed runtime was in-app Chrome/158.0.0.0 at 1280 × 720. The original
1042 HeadlessChrome guard was false and the named native adaptation passed.

| Row | Observed in upstream, ESM and classic |
| --- | --- |
| 1042 | Native adaptation passes and delivers `test` in one request |
| 1240 | Valid unmatched root declaration has no parser error or request |
| 1256 | Original valid threshold declaration has no parser error or request |
| 1272 | Actual `htmx:syntax:error`, strict source-not-null, zero requests |
| 1240 nonancestor control | Root overlaps the visible non-descendant. Native 0/false and zero requests |
| 1240 default root control | Native 1/true, one request and `Requests: 1` |
| 1256 threshold half | Actual .25/false quarter entry, no new request or lifecycle chain, stays `Requests: 1` |
| 1256 threshold zero | Native entry at first full exposure. No further entry or request at quarter or return |
| 1256 threshold half return | Actual new 1/true entry, one further request and `Requests: 2` |

Both roots used the identical observed offsets 0→220→295→220 in each mode.
The full native entry arrays are transcribed below with common rectangle
scalars factored out. Each callback carried one entry. The target names were
`intersect-root-half-target` and `intersect-root-zero-target`. Rectangle
column tuples give `(top, right, bottom, left, width, height)` and times are
the actual native `entry.time` values in milliseconds for each page.

| Root | Callback/entry | Ratio/flag | Root rect | Target rect | Intersection rect | Upstream time | ESM time | Classic time |
| --- | --- | --- | --- | --- | --- | ---: | ---: | ---: |
| Half | 1/1 | 0/false | (40,260,240,10,250,200) | (260,260,360,10,250,100) | (0,0,0,0,0,0) | 14534.30000114441 | 4084.5 | 3297.2999992370605 |
| Half | 2/2 | 1/true | (40,260,240,10,250,200) | (40,260,140,10,250,100) | (40,260,140,10,250,100) | 14541.80000114441 | 4092.3999996185303 | 3303.199998855591 |
| Half | 3/3 | .25/false | (40,260,240,10,250,200) | (-35,260,65,10,250,100) | (40,260,65,10,250,25) | 14575.10000038147 | 4125.60000038147 | 3336.5 |
| Half | 4/4 | 1/true | (40,260,240,10,250,200) | (40,260,140,10,250,100) | (40,260,140,10,250,100) | 14995.70000076294 | 4544 | 3751.5 |
| Zero | 1/1 | 0/false | (40,550,240,300,250,200) | (260,550,360,300,250,100) | (0,0,0,0,0,0) | 14534.30000114441 | 4084.5 | 3297.2999992370605 |
| Zero | 2/2 | 1/true | (40,550,240,300,250,200) | (40,550,140,300,250,100) | (40,550,140,300,250,100) | 14541.80000114441 | 4092.3999996185303 | 3303.199998855591 |

Initial half/zero counts were 0/0, first full 1/1, quarter 1/1, and return
2/1. There were no half config, beforeRequest, beforeSend, afterSwap or
afterRequest events in the quarter window. The source fixture records
identities and responses. I additionally read the actual trace to check event
order for each delivered request, since the fixture's phase predicate does
not inline-check the ordinal inequalities. All configurations were associated
with an actual `intersect` triggeringEvent and initially had no XHR. The
matching XHR carried status 0 beforeRequest/beforeSend, then 200 at the
swap/completion events. The ordinal sequence below is configRequest,
beforeRequest, beforeSend, beforeSwap, afterSwap, afterRequest, afterOnLoad.

| Mode | Root and phase | Config identity | XHR identity | Actual ordinals | Swapped text |
| --- | --- | ---: | ---: | --- | --- |
| Upstream | Half, full | 3 | 3 | 31,32,33,38,39,40,41 | `Requests: 1` |
| Upstream | Zero, full | 4 | 4 | 35,36,37,42,43,44,45 | `Requests: 1` |
| ESM | Half, full | 4 | 4 | 35,36,37,42,43,44,45 | `Requests: 1` |
| ESM | Zero, full | 3 | 3 | 31,32,33,38,39,40,41 | `Requests: 1` |
| Classic | Half, full | 4 | 4 | 35,36,37,42,43,44,45 | `Requests: 1` |
| Classic | Zero, full | 3 | 3 | 31,32,33,38,39,40,41 | `Requests: 1` |
| All three | Half, return | 5 | 5 | 47,48,49,50,51,52,53 | `Requests: 2` |

In all three modes, the literal 1272 syntax events at ordinals 14–16 had
`detail.error` own=true, type string, null=false, value `htmx:syntax:error`.
`detail.token` was own=true, null=false, with the actual type/value sequence
string/`:`, string/`.`, undefined/undefined. `detail.source` was absent,
type undefined, null=false on every event and omitted as a JSON object value.
Three expected syntax messages appeared in the upstream console. The two
candidate consoles contained no errors or warnings in the captured window,
and the same three genuine syntax events appeared in each DOM trace. Generic
error logging remains covered by Slice06 and the FC-03 arc criterion.

All 108 direct terminal records reconciled against the exact modes, run IDs,
case IDs, counts, contiguous sequence, timestamps, method and response status.
Each mode had five GET200 requests with empty bodies and 1042/default/half/zero
counts 1/1/2/1. The other 32 keys per mode remained zero. All nine HTTP assets
stayed frozen and the served lease was released after the reads. The 108 initial
and 108 final JSON snapshots, asset bodies and graph logs are under
`/private/tmp/lykn-p09-a03-gate.ssmkTR/s11-eb1d2ddd/`. Initial status manifest
SHA256 `6941313283ff7566e4f98a8556ce120acf2ad7b5782b6117346327ce1bd3089d`.
Terminal status manifest SHA256
`cf0235793a8cefe5960e11f8e9ec7ee6eef58bc4c7711397440e641f61de9f45`.

This exact pass establishes the previously unobserved below-half flag and
the positive return notification. The frozen b1e upstream 7/8 remains in the
record. Product/browser package behavior carries forward on identical c9
inputs. Independent closure accounts for all 23 original timed declarations
and follow-through, including obligations owned by later slices.
