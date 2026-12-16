# Slice 05 native verification

## First request-values smoke

The task source home is
`/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc03-core` on
`codex/project09-arc03-core-parity-timed-verified`. The smoke was run on the
clean fixture successor `297cce3e16870555307fa65ba00031abd739bf1e`.
I verified both attribution trailers and its exact runner/server delta from
`58e5d2c4d1b0cc67ee182db8099be38a13121f1e`. The product package inputs
are identical across those commits. The earlier 58 fixture did not run in-app.
Its page receiver key disagreed with the runner's observation key, and the
successor corrected the key and awaited the actual response before readback.

I independently ran real build/dist, the generated-manifest consumer, a
fresh no-import control, and their source graphs on exact 58 under the
audited native CLI 419ea3e2 and Deno 2.9.6. From the actual staged browser
adapter, Deno produced the genuine two-module classic IIFE. The staged
package contained no fixture files. The fresh runtime SHA256 is
`6549085a8e6237bdc501d335c4c3a0d4d1375bd87b4fef4aa10040121eb36783`;
classic SHA256 is
`9dc25fa48130697180a745fdeb5117dcf10d9cb5e3514d92ac7d0c794c0b4db8`.
I independently verified exact absent-dist `make test-suite` and canonical
`make check` on clean source-only 72bf and again on exact 58. For each
pin, they exited 0 with 1,662 tests, 76 steps and 482 documentation tests
under `make check`. These are intermediate exact gates for the named commits.
The final accepted Slice 05 source will require its own repository gates.

In the owned canonical source cwd, Deno PID 45704/session 12609 listened only
on `127.0.0.1:8118`. I checked that all nine asset URLs returned HTTP 200,
compared all compiled browser helpers and the independent staged product and
upstream bytes, and linked the complete concrete-reloaded 5-module ESM and
3-module global driver graphs without externals. All nine asset responses
re-read byte-identical after native checks. Link hashes, ESM then global:
`da24f1fdf1aee6ad19bb1b4e0664110f157bef825b1f2567bf17a0aadef71252` and
`e1cf6b9f1154d4c4a89623f2571519597d3a6d61b28681af2431b17e3d41f200`.
Served runner SHA256 is
`bcb7331eb7136826ed5a8ebffd355e80e522980988614ce0010676e120b694f7`.

I read all 18 receiver keys and confirmed empty histories before navigation.
I then clicked `Run values witnesses` once on each in-app page, upstream
first, then packaged ESM and classic. The fixture ran one programmatic
DOM `Send` click per mode. The exact fresh run IDs were
`s05-297-values-upstream-01`, `s05-297-values-esm-01` and
`s05-297-values-global-01`. All three displayed `6/6 checks passed`,
rendered the response text `accepted`, and had no captured errors/warnings.

| Smoke discriminator | Actual in upstream, ESM and classic |
| --- | --- |
| Local named text | Public `htmx.values(input, "post")` reads `alpha` from `text` |
| Related form GET boundary | Public `htmx.values(input, "get")` has the sole key `text` |
| Repeated name | Two values in an actual array returned by the proxy |
| Repeated order | `["first","second"]` |
| Proxy enumeration | Own keys `text, repeat, shared, omit, checked, multi` from the related form |
| Filter and real send | Exactly one config observation and POST, aliased filtered/unfiltered FormData, distinct parameter proxies, omitted field removed from both, repeated field present |

The direct origin body in all three modes was exactly the form-serialized
sequence below. It preserves both colliding `shared` entries, excludes the
unchecked box and filtered field, and retains both selections.

```text
text=alpha&repeat=first&repeat=second&shared=form-value&checked=yes&multi=one&multi=two&shared=button-value
```

I independently re-read all 18 terminal histories. `params-65` had one
POST each at the recorded receiver times 1797358512535 (upstream), 1797358520321
(ESM) and 1797358527808 (classic). The other five keys in every mode stayed
zero. The fixture's actual swapped response gives the response observation.
The origin history records method, body and receipt time. The smoke recorder
does not capture headers or response status fields in its history schema.
The lease was released once the read finished.

Raw asset bodies, linker logs, all 18+18 receiver histories and exact manifests
are under `/private/tmp/lykn-p09-s05-root.YfLwk4/297cce3e-smoke/`. Initial and
terminal status manifest SHA256 values respectively:
`260d984ed5c0297df07e07e244a1f6fdfbbddc0d7eed52d575f0f56a7787b9a6` and
`f02c6b2599a844e6d96287e5424fc61093f04af101bc9c2130d0d75a378eb333`.
The intermediate Make logs and actual package/stage artifacts are under the
same root scratch directory.

This is one smoke POST and six inline subchecks per mode. No ledger row or
upstream declaration is accepted wholesale by this packet. The full A
collection/include/filter/public proxy assertion walk, B values/headers, C
validation/multipart/options/dialogs, mixed cases and final gates remain open.

## Expanded collection, proxy, value and header packet

The first expanded candidate landed at `6c8357c793790aae842725b59e0e3294cf3e29cd`.
I independently ran its exact clean, absent-dist `make test-suite` and
canonical `make check`. Both exited 0 with 1,662 tests and 76 steps, plus
build, lint and 482 docs in `make check`. Real build and dist, an actual
generated-manifest consumer, cold no-import and both graphs passed. The stage
had no fixtures. Its runtime SHA256 is
`110682633439aa21cd6bc571e7c7dc20c0e911091f936125c6867f414761e7eb`;
the classic IIFE from the actual staged browser entry is
`4e8b31d54b35de33d282c03e30f7128f0d1c4c387b2e9c31296ca9ecad172ede`.
Source-only ee161bad also passed these package and stock gates at its own
intermediate pin. Its runtime and IIFE were
`6b254c18a2d1374c1d47a8fc78a212a67c3110f43b8bd2515a002084562fa7ab` and
`faa651b1a8e112a3a651f38ca68e16d6f38ff483f20a8e4e6f2a8ea855a7cdd5`.

Before the first expanded browser run, I caught two source handoff commits
with a literal escaped newline joining the two attribution records. The old
branch `codex/project09-arc03-core-parity-timed-verified` retains both cec6
and eef6. The source owner recreated the two scoped commits using normal Git
commits from 6e3c and selected a new local branch
`codex/project09-arc03-core-parity-values-verified` in the same worktree.
I checked both new parents, the same full trees, two actual parsed trailers
per commit, the old ref still at eef6, and zero whole-tree diffs:

| Old commit | Recreated commit | Identical tree |
| --- | --- | --- |
| `cec6ce1e5c5e042da7306513dcbb082c3d1d22e9` | `089181d4c5b290cea9cfbd3db925a6cb1d5a6994` | `c8789256b7d34994a9c6f91c87c65df8f7bda416` |
| `eef6d9166ee2a60aa4defeb03276f629479aa9ee` | `2d1b968d59fe4bcfb607debe0c83f62d18f7128a` | `a3ea354792c4123018b2151f57c56acfe4ceb5eb` |

The product package inputs remained identical to tested 6c. There was no
expanded browser run on its interim fixture commits or on either old ref.
The observations below are from exact clean `2d1b968d`. They retain the earlier
fixture-only repairs to capture proxy phase values before later mutation,
use the source-shaped inner POST owner for include-24, and require exact
wire body equality. These did not change product behavior. The plan accounts
for the source metadata correction as corrective handoff 1/5.

I checked that owned PID 9155 in the canonical cwd served the actual nine
HTTP assets on `127.0.0.1:8118`, and each returned 200. They matched the
fresh fixture outputs, independently staged product and pinned upstream.
Both concrete-reloaded graphs linked without externals (5 ESM / 3 global)
at SHA256 `81cd709886a43f316fea627ed325c24129c0a922f8e65a8ecf725bdb59c10195`
and `dff5184b0cfa17f37284c1ec104efeff1abc5b881b28548abcfecb8dd43ac363`.
Served runner SHA256 was
`f2e8339dc4b4b55476dc24424fd044ee99b0ed44d50fda73710b1f616afbde67`.
All nine bytes remained frozen through direct receiver postflight.

All 54 receiver histories were empty before navigation. One in-app
`Run values witnesses` click per mode followed upstream, ESM and classic
order using `s05-2d1b968d-values-{upstream,esm,global}-01`. The runner uses
ten programmatic DOM clicks per mode, with the API567 button contributing
state and no request. All modes showed `22/22 checks passed`, rendered the
expected responses and had no captured errors/warnings. Both candidate row
vectors matched upstream after accounting for their distinct current URLs.

| Subcheck group | Actual observations in every mode |
| --- | --- |
| Input and related form | Explicit POST and default verb read `alpha`; GET enumerates only `text`; repeated values are `first, second` in order |
| API567 | Ordinary own keys `text, repeat, shared, omit, checked, multi`; click-phase submitter `null → buttonValue → null`; JSON and Object.assign both preserve `{"t1":"textValue"}` after removal |
| API587 | `[rey,rey] → [rey,rey,test] → [bob,jim] → [hi,jim] → [override,jim]`; push and toString return undefined; FormData symbol tag remains FormData and Reflect.set fails |
| Include | External form `one,two`; closest keys `closest-one,closest-two`; this keys `this-one,this-two`; inherit keys `inherit-two,inherit-one`; separate form-descendant POST below |
| Params | Filtered/unfiltered FormData alias and their parameter proxies are distinct. Both see removal of omit and preserve repeated values. |

Every nonzero key was exactly one POST in every mode. I directly
reconciled all nine ordered bodies and seven retained origin header fields
per mode in a 54-record terminal read. `HX-Request` was `true`;
`Content-Type` was `application/x-www-form-urlencoded`; `HX-Current-URL`
matched the exact page under test. The differing fields are listed below.

| Key | Body | HX-Trigger | HX-Trigger-Name | HX-Target | Custom i1 header |
| --- | --- | --- | --- | --- | --- |
| params-65 | Identical ordered body to the first smoke above | send-values | shared | response | absent |
| include-24 | `i1=test` | include-close-owner | absent | out-include-close | absent |
| vals-11 | `i1=test` | vals-basic | absent | out-vals-basic | absent |
| vars-11 | `i1=test` | vars-basic | absent | out-vars-basic | absent |
| vals-78 | `i1=child` | vals-parent | absent | out-vals-parent | absent |
| vals-91 | `i1=best` | vals-input | i1 | out-vals-input | absent |
| headers-11 | empty | headers-basic | absent | out-headers-basic | test |
| headers-57 | empty | headers-parent | absent | out-headers-parent | child |
| headers-69 | `i1=test` | headers-input | i1 | out-headers-input | best |

The remaining nine keys in each mode stayed zero. The fixtures do not claim a
raw status field in the origin history; successful response swaps were read
from the actual DOM. Assets, graphs, manifests and all 54+54 native receiver
snapshots are under `/private/tmp/lykn-p09-s05-root.YfLwk4/2d1b968d-ab/`. Zero manifest SHA256
`efe8d1791ed64bc9809f5a68c41bddce2f6fd13c4e65fba3cc07ed0e05060949`;
terminal manifest SHA256
`d53fe00f6fdd021d2b4af2924b93893011fb4a111cc5bfc0b8b4d92f62fa4070`.
The lease was released after direct readback.

This packet covers the explicit 22 subchecks per mode. The API567 fixture
uses a processed plain form and a real DOM type=button click, with the
original submitting route still a separate composition obligation.
API587 also retains the original exact-method assertion boundaries in the
source map. Delayed expressions, evaluation disabled, the rest of the
68/49 collection and expression declarations, validation, multipart and
dialogs still require their own verification. No full RV row is inferred.

## Upstream native dialog bridge probe

This was an isolated upstream-only readiness check, under the recorded
`c2-native-dialog-bridge-protocol.md`. The scratch Lykn server was compiled
by the same audited native CLI. It served unchanged pinned upstream 2.0.11
SHA256 `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`.
Source SHA256 `3fb1b2ba22f00b5ec5509897efbfc49e581ccf269a73771ea5677846461b04c1`;
emitted server SHA256 `56cbb6029da5aad63c625148382602b46a5dba70a578d1d0272690b4f1b88a2e`.
Owned PID 33260/session 85715 only listened on `127.0.0.1:8121`. Real page and
asset HTTP 200, exact upstream byte identity and both zero receiver histories
were independently confirmed. The test page source declared `Sure?` and
`test prompt`; the confirmation button exposed the configured `hx-confirm`
value and the initial rendered text was `Pending confirmation`.

In the in-app browser, I invoked one actual button click for confirmation.
It timed out waiting for the click dispatch. The documented dialog bridge
returned no handle after the timeout. No agent accept, dismiss, second click
or prompt action was made. A subsequent read of the actual DOM showed
`accepted` for confirmation and `Pending prompt` for the prompt. The
second documented modal lookup still exposed no handle. No browser errors or
warnings were captured in the available console window.

The first observed direct confirmation history had one real GET, empty
body, `HX-Request: true`, no `HX-Prompt`, receiver timestamp 1797362824820
and actual response 200. The prompt key was still zero. I cannot attribute
the confirmation result to an observed dialog or an explicit dialog choice,
and this check established no acceptance/cancellation/prompt parity.
The known foundation is the literal click timeout, absent modal handle, DOM
response and genuine receiver arrival. There was no product candidate run.
The prompt trial was not attempted in this scope after the unexpected
reference result.

All scratch source, actual output, asset bodies and both initial/terminal
histories are under `/private/tmp/lykn-p09-s05-root.YfLwk4/dialog-bridge`. The confirmation
terminal JSON hashes to
`4869712256731690012776cbca030b5cd177ce367653b4d771a1a20181c6b0de`;
the two zero states and terminal prompt state hash to
`a6c6649483b13b33175694715101d7b78e817b3e4910ee6ebabbc5f97c8d3151`.
I stopped only the owned listener after the reads, with normal terminal
interrupt exit 130. Port 8121 was free of that process afterward.

### One documented pending-click recovery

Planning `3d8c429f` issued a single distinct readiness method. The exact
same upstream page and asset were served by the same immutable Lykn output
in a fresh owned process, PID 38382/session 32526 on 8121. Both new receiver
histories were observed zero before navigation. No dialog or result was
injected. The recovery reads the documented dialog handle while the real
click is still pending, rather than after the click's timeout.

On the first fresh page I launched one confirmation click. The first
documented lookup returned no dialog at 8.52 ms while the click was pending.
The seventeenth read returned a real `confirm` handle at 42.26 ms while the
click was still pending. Its actual tool `accept()` returned successfully at
55.63 ms. The original click completed at 264.79 ms and the UI showed
`accepted`. The configured `Sure?` is independently attested by the page
attribute. The dialog object exposes type and actions, not message text.
The origin recorded just one GET with empty body, `HX-Request: true`,
no `HX-Prompt`, HTTP 200 and receiver timestamp 1797363254337. The prompt
counter was independently still zero before navigating its fresh page.

On the second page I confirmed the configured attribute `test prompt` and
launched one prompt click. Forty-eight documented queries launched while the
click was pending produced no prompt handle (last read returned at 98.83 ms).
The click operation itself completed at 279.23 ms. The DOM stayed
`Pending prompt`; the actual in-app error observed from pinned upstream was
`Error: prompt() is not supported.` with a throw in `upstream.js`.
This is an observed host limitation for real native prompt, not an inference
from the polling count. No prompt value or other modal action was submitted.
The direct terminal prompt history stayed empty and the confirmation history
was byte-identical to its preceding read.

The confirmation terminal JSON hashes to
`59d5faf5eb772ebc13280b36b156b8d698fb7fe3b13ddf930619d8f2a2f1f0b8`;
the prompt terminal state hashes to
`a6c6649483b13b33175694715101d7b78e817b3e4910ee6ebabbc5f97c8d3151`.
The raw inputs and outputs, including both independent trial sequences, remain
under `/private/tmp/lykn-p09-s05-root.YfLwk4/dialog-bridge`. I stopped only the owned
new server after readback with normal interrupt exit 130.

The pending-click method is demonstrated for native confirmation. The
in-app host has explicitly rejected native `prompt()`. No later dialog
method, alternate browser or modified browser built-in was used. These
readiness results apply to pinned upstream, with C2 candidate behavior and
native prompt acceptance still open.

## Validation and multipart reference hold

On clean `daff71b8ba2eacd4aa2db2f4ffbfb02b682448f9`, the source adds exactly
the five Lykn validation fixture files. The product inputs match the actual
build/dist/consumer and no-import stage independently verified at
`0d15c309a1c6a841217eadf50820cb053d563db9`. The new staged runtime SHA256 is
`ac02cae565a42128f4c882d7854657918e96caca68c0a9b0faa997b57a463c51` and actual
browser-adapter IIFE SHA256 is
`5070416d9cc69adc4e2bbb102830649bf188249602a7670dcc990ce8085f92ea`.
The earlier product candidate 405c44f4 passed absent-dist stock tests
(1,662/76), canonical Make (+482 docs), and actual built/staged consumer
and no-import checks at that distinct pin.

From owned Deno PID 46332/session 51125 I independently received nine 200
assets, confirmed the actual fixture and independently staged product bytes and
linked complete concrete HTTP graphs (5-module ESM and 3-module global).
The exact served runner SHA256 is
`59bedccb76f0f1f1e6d869d82202b6cd107db71b0004cc3e53824b0d25b44a51`.
I verified all 57 mode-qualified receiver keys initially zero. The actual
native in-app upstream page used the real root route and
`s05-daff71b8-validation-upstream-01`. Its one `Run validation witnesses`
click yielded **24/25**, with no console errors. The handoff and the initial
status locator named 24 total, but the visible DOM and receipt contain 25 rows
including the valid ordinary include control. The locator timed out while
waiting for the incorrect denominator. The completed 24/25 is the actual
observable run, independent of that readout mistake.

The sole failed row was `validation-formnovalidate`. It had no actual swap
or send, and the origin key stayed zero. This was the reference on the
fixture's `type=button` and form `hx-trigger=click` topology. Original
upstream line 55 uses native default submission on the form through an actual
`type=submit formnovalidate` button. Under the frozen adaptation the request
trigger can run before the form's submitter click tracking. The exact original
source-shaped correction is a fixture concern. No candidate hypothesis is
tested by the failed upstream oracle.

The other 24 observations passed on actual upstream. They include
required-field validation and halt, post-callback native error-message
readback, actual report focus and cancellation, ordinary noValidate and
indirect controls, credentials and timeout options, omission of authored HX
headers, two genuine named files and blank-name omission, and the two DELETE
encodings plus native GET body dropping. Multipart used actual browser
boundaries and Deno native multipart parsing. These are reference-only
observations at this revision.

I read all 57 terminal receiver keys and rechecked all nine served files
byte-for-byte. Upstream sent 16 real requests. The failed formnovalidate
and both report-only keys stayed zero; all 38 ESM/classic keys stayed zero
as their pages were unvisited. All received methods, body/field details and
terminal histories are under `/private/tmp/lykn-p09-s05-root.YfLwk4/daff71b8-c1/`, with initial
status manifest `17727c442e23f871663cf75456395bc0842a38db564f890d796699d2ece1a53f`
and terminal `c1ad8ceedaa3436bd24d16302aea7e18e789cc9c81e0f7d0790dfb4142e3c142`.
The source stayed clean and the lease was released after these reads.

## Corrected finite validation and multipart packet

The exact source is `1429f94103d9eca22afb4cffcf1a0010694c53e4` in
`codex/project09-arc03-core-parity-values-verified`. I verified a clean tree,
its two actual contiguous parsed attribution trailers, and a one-path diff
from the retained failed `daff71b8` predecessor. The fixture case now uses the
upstream default form submit and a real `type=submit formnovalidate` button.
The correction is in `examples/htmx/arc03-validation/cases.lykn`. Actual
product/package inputs are byte-identical to the independently built and
staged 0d15c309 input set, with real generated-manifest consumer and no-import
checks, core graph and staged-adapter browser IIFE.

I independently ran exact absent-dist `make test-suite` and canonical
`make check` on both clean daff and clean 1429 in an isolated clone. Both
recipes exited 0 on each pin with 1,662 tests and 76 steps. Build, lint and
482 documentation cases passed under both `make check` runs. The actual
`daff71b8-{no-dist-test-suite,make-check}.log` and
`1429f941-{no-dist-test-suite,make-check}.log` are in the scratch root.

The owned in-app serving lease was PID 65110/session 5763 at
`127.0.0.1:8118` in the canonical source cwd. I verified nine actual 200
served assets, exact product and upstream bytes, and complete concrete-reload
5-module ESM and 3-module global graphs with both actual links exiting 0.
Only cases.js changed from daff, at SHA256
`196eb0fe1e8032e4f439ded3894bd83677cf4d20f0fdc59ad98bb0da200f1b8d`.
The two actual complete bundles still have hashes
`5a341838b797118627b54d68a3579214b18e37ef84e72d2c8f24b32639083809` and
`8c3921014452a586531162edb742ed9cba6801c09c24373cd93e42553f1c6e6e`.

There were 57 fresh zero histories before navigation and one in-app
`Run validation witnesses` click per mode. Upstream ran first, then packaged
ESM and classic, using `s05-1429f941-validation-{upstream,esm,global}-01`.
The driver performed 27 programmed DOM clicks and two explicit focus resets
per mode. All three pages showed **25/25 checks passed** without browser
warnings or errors. The complete observed UI JSON vectors matched after
allowing each actual mode/run URL and native multipart boundary value to
differ. The observed states include:

| Scope | Actual result in every mode |
| --- | --- |
| Include | The ordinary supported root supplied the expected `normal` field |
| Invalid required field | No request before correcting it; genuine failure and halted records point at `required-input`, `valueMissing=true`, one error and the actual browser message |
| Mutable validation event | Failure event saw `Original custom error`; DOM and collected later error both read `Updated by the failure listener` |
| Native formnovalidate | One actual POST with `i1=`, trigger `form-no-validate-form`, target `form-no-validate-output`, real response rendered |
| Focus and first-error reporting | Enabled moves focus from the Run button to `report-first`; disabled and first-event-prevented stay on the Run button; prevented case still has two native failed fields and halted error count 2 |
| Native options | Config retains the HX request key, credentials=true and timeout=1234. Actual XHR credentials/timeout match. Origin author HX headers absent, native content type `text/plain;charset=UTF-8`, body `i1=headers` |
| Multipart | Attribute route `test.txt`, form-enctype route `form.txt`; both exactly one `file` with MIME `text/plain`, bytes `Test`, size 4. Blank filename route had zero parsed fields. All used browser-generated multipart boundaries. |
| Method placement | Native GET with URL mode disabled sent no body or i1 query. Contextual DELETE with only GET configured sent body `i1=value`. Configured DELETE URL placement sent `&i1=value` and an empty body. |

I read all 57 terminal histories, matching mode, run, case, count, method,
query, body, content type, native file observations, relevant HX headers and
receipt timestamps. Each mode sent 14 POST, one GET and two DELETE requests.
Only the reporting and prevented-reporting keys stayed at zero in each
mode. Total 51 sends. Direct reads confirmed all nine served assets were still
byte-identical. The worktree remained clean at exact 1429 and I released the
owned lease after readback.

The observations, histories, served asset bodies and link logs are under
`/private/tmp/lykn-p09-s05-root.YfLwk4/1429f941-c1/`. Initial manifest SHA256
`f091aa3e790712fc2dd85f0eff52147aea2107b3df402ab520f6ca342b9b1d49`;
terminal manifest SHA256
`0d67a57b85ab75bcb31153c73d5c2d37809e79c2cba54b72f6a219fbdaa3ac22`.
The earlier 24/25 reference failure and untouched candidate keys are retained.
The native listener in validation141 stands in for the exact later
API/_hyperscript caller. Browser GET body suppression is observed independently
from the original mocked-XHR assertion. Generic timeout lifecycle and
imperative multipart caller tests remain mapped to their owners.
This completes the finite C1 verification packet. The full slice remains
open at the recorded native prompt boundary, with the remaining A/B/C2 and
mixed-file obligations visible in its plan.

## Native confirmation and the in-app prompt recheck

At source `b8c2fc92c2770f9393381104c924b20fd734e6bf`, I first used
the separately owned loopback reference probe with the real htmx 2.0.11
bundle (SHA256 `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`).
The Operator originally allowed a browser exception for prompt. Chrome
was unavailable as a browser provider, and opening the installed app
expired at the computer-control layer. No desktop browser prompt test ran.
On the Operator's subsequent request to use the in-app browser, I clicked
the pinned upstream prompt control once there. At 22:07:34 UTC on
2026-12-15, the browser console again reported
`Error: prompt() is not supported.` at upstream.js:1:43916. There was
no dialog handle, the result remained Pending prompt, and the exact
receiver history was empty. No port prompt controls were activated.

I used the real in-app browser for the seven confirmation controls, first
upstream and then ESM and classic, once each. All 21 controls reached
their expected terminal states without browser warnings or errors. The
initial read returned zero on all 33 receiver keys. Five native dialog
handles per mode received the recorded choice before click completion.
The two other controls completed without a dialog.

| Case | Actual native action | Owner text and receiver per mode |
| --- | --- | --- |
| Normal confirmation | Accept | Clicked! and one GET |
| Cancellation | Dismiss | Click Me! and zero |
| Question | Dismiss | Click Me! and zero |
| Confirmation handler calls issueRequest() | Accept | Clicked! and one GET |
| Confirmation event question field | Dismiss | Click Me! and zero |
| Handler skips the built-in dialog | No dialog | Clicked! and one GET |
| No confirmation attribute | No dialog | Clicked! and one GET, with authored HX-Prompt retained |

Every browser receipt field matched the upstream receipt across the three
modes, with differences confined to the corresponding mode and run in
the confirmation request URLs. I read all 33 final origin histories,
including the 12 actual GETs, nine activated controls with zero requests,
and 12 unvisited prompt keys with zero requests. Each GET used the exact
case path and query, empty body, HX-Request true, and matching HX-Trigger
and HX-Target. Three no-attribute GETs preserved the authored HX-Prompt
value. All nine directly read asset bytes matched the reviewed hashes.

Raw files are in `/private/tmp/lykn-p09-s05-confirm.YuNSdd/`. The initial
manifest SHA256 is `0b2b36dde51f1f939bed7a50152dab2556c790699c2ef88aec4cc1b491ca298a`.
The terminal manifest SHA256 is
`b8df48d69e768a508e0fbc23fc40ecec28f86909c93fd169ac752cab1acd1fab`.
The confirmation evidence supports continuing the separate request-values
and headers work in-app. Native prompt acceptance remains open.

## Request expressions, headers, and GET cache controls

Source `1e1c932d4519bd885a925e758b5c2fefdc0b8442` adds five fixture files
to product pin `f417026e1d07245e9d16c6db7d3b95260e7d1348`. The pinned
CLI's real build/dist, staged consumer and no-import control, core module
graph and real browser adapter passed on the product pin. The served
runtime and adapter bytes match those independent outputs. All nine
served files were byte-identical before and after the browser runs.

I used `s05-b08-1e1c-upstream-01`, `s05-b08-1e1c-esm-01` and
`s05-b08-1e1c-global-01` in the in-app browser in that order. One trusted
Run per page drove 52 DOM clicks per mode. All three pages completed
**52/52 source cases** (26 hx-vals, 11 hx-vars, 12 hx-headers and three
GET cache controls). I read 156 initial zero keys and 156 terminal
histories directly. The fixture displays the actual method but leaves it
outside the case predicate. I independently matched the method to every
receiver key. Each mode issued exactly one POST in each of the 48
sending expression/header cases, and exactly one GET for each GET
control. The only zero was vals330, for 153 total actual requests.
Its delayed cancellation receipt matched across modes, including the
original Event identity and actual configRequest veto.

For headers69 and139, the form sent `i1=test` and the separate custom
header was `i1: best`. Each cache control sent one GET with an empty
body. The key was absent for get88, `true` for the id-less target in
get105 and `foo` for get122. The disabled-evaluation cases vals272,
vals295 and vars155 each observed one expected event and no value
fields in all modes. Upstream also printed three expected
`htmx:evalDisallowedError` diagnostics. Packaged ESM and classic printed
no warnings or errors and reported the same three events.

The browser case vectors differed in seven initial markup strings only,
each containing the actual mode/run-specific receiver URL retained in
a form field. The preflight link check caught an unsupported generated
helper syntax while the fixture was being authored. The revised fixture
linked and completed the recorded in-app runs.

Raw snapshots and assets are in
`/private/tmp/lykn-p09-s05-confirm.YuNSdd/b08-native/`. Terminal SHA256:
upstream `47f33439ee629ff2a4a44bc9a7eb899a4db4f2df7b548ef1908891603413a051`,
ESM `4f5494cf07adb0a50bd0b88ff0d94f8b4b1b66dbfd1acf34344909497caab375`,
classic `649d4b9c1f47a6bef0ed462f850aea167693a160b9c468e19cf26886e539f63d`.

## First collector reference run

Exact source `2a45f2eaf6b26fd667a3efc715aeaf2e035b135a` served
runner SHA256 `11abc63374c6c7b4e35b74084ac1b4c83b5becf4d546ea528e3a38813f01dea9`.
I verified all nine SHA256s against the frozen handoff and confirmed
111 initial empty receivers. One Run in-app at
`s05-a09-census-upstream-01` completed **31/37** with no console
warnings or errors. The terminal origin histories showed 12 POSTs,
three GETs and 25 getter-only zero keys. Both candidate modes were
unopened and their 74 receiver keys remained at zero.

The five filter cases (params11, params29, params47, params65, params83)
and absent-filter control all issued empty POSTs, swapped the expected
response and reported native alias/distinct identities. Every observed
named field was null through both FormData references. For these six,
the helper's response target was the request-owning form itself.
`run-request` assigned `output.textContent = ""` before clicking that
form, removing its inputs. The response reset is needed for the shared
response node. The six fresh form targets already have an unused
response state and carry named inputs that must survive until the
native click. This explains the six matching upstream failures with
one fixture fault.

Raw initial and terminal counts and served bytes are in
`/private/tmp/lykn-p09-s05-confirm.YuNSdd/a09-native/`. Terminal
manifest SHA256 is
`a4eb4b0d958cc2f01f3d218046d68de6df88ac64554fd9f9ca72dc2563c709be`.
I released the lease for an evidence-led fixture correction with fresh
run keys and an upstream-first retest.

## Corrected collector, filter, and public values run

Exact source `2ad18a45f4d2a25017363bd51ec84a12d45a6ee8` contains the
runner-only correction directed by iteration15. The served runner SHA256
was `e4cf633dd96eb9d50c35943ccc82fee2f64669f8d4be55291bea4187ed74ca37`.
All nine assets matched the frozen handoff and remained byte-identical
through the browser run. Staged package inputs match independently
verified product pin f417026e. The exact corrected source passed the
no-dist test suite (1,662 cases and 76 steps) and `make check` (same
suite, plus 482 documentation cases) in a clean detached clone.

I used one in-app Run at each new key `s05-a09-owner15-upstream-01`,
`s05-a09-owner15-esm-01`, and `s05-a09-owner15-global-01`, in that
order. Each displayed **37/37 collector checks passed** with no browser
warnings or errors. The reviewed fixture performed 15 programmatic
clicks and six focus calls per mode. The detailed case vectors are equal
after normalizing their literal mode and run query parameters only.

The five parameter-filter forms each had three real named controls before
the reset guard and immediately before click. The absent-filter control
had one at both points. For none and allow-list, native FormData objects
were distinct. For absent, wildcard and both exclude cases, the native
references were aliased. Parameter proxy objects were distinct in all
six. The six origin bodies were respectively empty, all three fields,
i1 and i3, i2 for each of the two excludes, and one=value for absent.
In the exclude cases the two removed keys read null through both native
references. In the no-parameters case the separate unfiltered reference
still held all three values. The previous 31/37 run remains above.

I checked all 111 initial zeros and all 111 final receiver histories.
Per mode, parameters185/193/300 each sent one GET. The encoder case
sent four actual POSTs with bodies empty, `foo=bar`, `foo=bar&do=rey`
and `foo=bar&do=rey&do=blah` in order. The eight remaining active
subjects each sent one POST, including API567 with
`t1=textValue&b1=buttonValue`. Twenty-five getter-only keys per mode
stayed zero. Overall this was 45 requests and 75 terminal zeros.

Raw snapshots and assets are in
`/private/tmp/lykn-p09-s05-confirm.YuNSdd/a09-retry/`.
Initial manifest SHA256
`19e63c7af861a9f660e6f06036ebf575bd2b189f5bd5e556eeaf1afc4662b8ed`.
Terminal manifest SHA256
`ff2dfbbc1c8ea03aa9301a2db5392761eeb0535daf570e9dde29efc3e98e1d2f`.
Exact gate logs are in
`/private/tmp/lykn-p09-s05-confirm.YuNSdd/2ad18a45/`.

## Include and selection reference run and ESM discrepancy

Exact source `01620fc6e1d6ed433cf582482d59da345557a38f` adds five
fixture files. Product/package inputs are byte-identical to independently
built and staged f417026e. The exact fixture commit passed the no-dist
test suite (1,662 cases and 76 steps) and `make check` (same suite
plus 482 documentation cases) in a clean detached clone. All nine
served asset hashes matched the frozen handoff and remained identical
throughout the browser run.

I verified all 120 initial receiver keys were empty. One trusted Run
on `s05-i10-0162-upstream-01` in-app completed **75/75** across 40
declarations and 75 actual sends. One Run on
`s05-i10-0162-esm-01` completed **55/75**. All 55 include and
light-DOM stages passed with real sends. All 20 stages under the five
open ShadowRoot declarations failed before sending. The browser logged
20 instances of `TypeError: parameters.startsWith is not a function`
inside packaged `filterFormData`. The first wait reached its observation
deadline before the 20 bounded failures completed. I then read the final
55/75 receipt without submitting a second Run. Classic was unvisited
and all 40 classic receiver keys stayed at zero.

The 120 final receiver histories therefore contain 75 upstream requests,
55 ESM requests and 45 zero keys (five ESM shadow declarations and 40
classic keys). Both executed modes sent one GET for include53. Each
remaining actual request was POST. The native stages used benign
select, text and checkbox values. Source inspection shows that a
missing attribute at a non-Element ancestor can return false, and the
current input filter's explicit null/undefined/empty check allows that
value through to a string method. Pinned upstream uses a truthiness
guard at the filter. This explains the observed failure without a
change to the tested shadow markup or the real browser substrate.

Raw histories and assets are in
`/private/tmp/lykn-p09-s05-confirm.YuNSdd/a10-native/`.
Initial manifest SHA256
`ff0e3214464c68be83ccba78cede3c85fb75ed6965c665ce59b27320e8759952`.
Terminal manifest SHA256
`42e2e5983b56ed5ed1b632f12035e3389fb9a7e6ce21586480945bbebd2f98ec`.
Exact gate logs are in
`/private/tmp/lykn-p09-s05-confirm.YuNSdd/01620fc6/`.
