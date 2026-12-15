# S05 A intake and declaration map

**Status:** preparatory source/assertion review only. This is not product
acceptance, browser evidence, package verification, or closure of any ledger
row. CC owns the active A source lease; root owns browser actions and exact
gates.

## Pins and scope

I read the issued A prompt, slice plan, ledger, and source assertion map at
planning commit `341d1f14`; the immutable source entry remains
`eb1d2dddb8130103ff2c6f62331540eb06f90020` on
`codex/project09-arc03-core-parity-timed-verified`, worktree
`/Users/oubiwann/lab/lykn/lang/.worktrees/project09-arc03-core`. The upstream
contract is htmx 2.0.11 at `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1` in
`/private/tmp/lykn-htmx-baseline.nAtBUK1S/upstream-core`.

The issued denominator is 68 A declarations: 34 `core/parameters.js`, 29
`attributes/hx-include.js`, and 5 `attributes/hx-params.js`. This list maps
each case to a semantic obligation or its explicit later owner. It does not
assert that any case has been run or accepted. Private-method calls retain
their API09 method-level obligation even when public `htmx.values` or a real
request demonstrates the same underlying collector behavior.

## `core/parameters.js` — 34 declarations

| Upstream line | Assertion to preserve | S05 allocation / method boundary |
| --- | --- | --- |
| 12 | Standalone input returns its named value. | A collector; original call is private `getInputValues` (API09 method assertion). |
| 18 | Standalone input works for GET. | A collector; private method assertion stays API09. |
| 24 | Non-GET input includes its related form's other control. | A related-form collector; private method assertion stays API09. |
| 32 | GET input does not include other related-form controls. | A GET/non-GET boundary; private method assertion stays API09. |
| 40 | Non-input element includes related form on POST. | A related-form collector; private method assertion stays API09. |
| 47 | Non-input element does not include related form on GET. | A GET/non-GET boundary; private method assertion stays API09. |
| 54 | Form values are collected for GET. | A form collector; private method assertion stays API09. |
| 61 | Form values are collected for non-GET. | A form collector; private method assertion stays API09. |
| 68 | Duplicate names read as an array. | A proxy and repeated-value semantics; private method assertion stays API09. |
| 75 | Repeated values retain element order. | A FormData ordering; private method assertion stays API09. |
| 82 | Empty strings remain in repeated values and retain order. | A FormData/proxy semantics; private method assertion stays API09. |
| 88 | `hx-include` can include a form and repeated values. | A include expansion plus dedup/order; private method assertion stays API09. |
| 96 | `hx-include` can include one input without unrelated form fields. | A include target scoping; private method assertion stays API09. |
| 104 | Multiple included inputs are collected. | A selector list and repeated values; private method assertion stays API09. |
| 112 | Multiple input targets plus a form preserve the source pair sequence. | A include/form dedup and order; private method assertion stays API09. |
| 120 | URL encoder handles empty, scalar, and repeated object values. | Underlying encoding is A; exact private `urlEncode` call remains API09. |
| 127 | Last focused button contributes its name/value. | A submitter tracking/value semantics; private method assertion stays API09. |
| 144 | Last focused submit input contributes its name/value. | A submitter semantics; private method assertion stays API09. |
| 161 | Submitter is omitted after focus moves within the form. | A stale-submit state; private method assertion stays API09. |
| 173 | Submitter is omitted after focus moves outside the form. | A stale-submit state; private method assertion stays API09. |
| 185 | Clicking a nested button child still contributes the button pair. | A real native descendant click and submitter identity; private method assertion stays API09. |
| 193 | Real GET request places values in the URL and swaps response. | A observable query/wire path. |
| 203 | Clearing `methodsThatUseUrlParams` places GET values in the request body. | Carry to C: request-method configuration; preserve browser/native GET-body limitation rather than fabricate wire behavior. |
| 220 | With the test file's contextual config, DELETE parameters go in the body. | Carry to C: request method/options; this is not evidence of clean default behavior. |
| 231 | Configured DELETE URL parameters appear in the query. | Carry to C: `methodsThatUseUrlParams` configuration. |
| 247 | Input inside a disabled fieldset is excluded. | A successful-control semantics; original private-method call stays API09. |
| 254 | Form-associated custom element's actual `formdata` event contributes a pair. | A native browser FormData/event semantic; original private-method call stays API09. Use a real form-associated custom element, not a substitute class behavior. |
| 284 | Proxy property assignment of `null` does not throw and reads back the string `"null"`. | A FormData proxy/native coercion semantic; original private-method call stays API09. |
| 292 | `URLSearchParams` can consume the returned proxy and encode a scalar. | A proxy iterator/coercion semantic; original private-method call stays API09. |
| 300 | GET query serialization follows input order, including repeated names. | A observable request path/order. |
| 318 | POST body serialization follows input order, including repeated names. | A observable request path/order. |
| 337 | Real selected `File` is transmitted in multipart form data without authored content type. | Carry to C: multipart; retain a real `File`, native XHR/FormData, and browser-generated boundary. |
| 365 | Blank-filename `File` is omitted from multipart data. | Carry to C: multipart native file semantics. |
| 392 | `htmx.ajax` values can transmit a real `File` in multipart form data. | Carry to C for native multipart semantics; the exact imperative `htmx.ajax` call remains API09, not Arc08. |

The DELETE assertions at lines 203, 220, and 231 must be read as a sequence.
Line 203 leaves `methodsThatUseUrlParams` set to `['get']` in its `finally`
block. Line 220 therefore exercises DELETE with that contextual configuration
and observes a body; it does not establish the clean default. The clean default
is `['get', 'delete']`, which sends DELETE parameters in the query. Line 231
adds `delete` to the contextual list and observes query placement. C must retain
both the actual clean default and these exact contextual mutations/results.

The direct `htmx._('getInputValues')` invocations at lines 12–116 and 247,
254, 284, and 292 are not discharged by a similar browser request alone. S05
can establish the underlying behavior through the public method and real
request path, while exact private-inspector method assertions remain API09.
Likewise, line 120's direct `htmx._('urlEncode')` invocation remains an API09
caller assertion even if A observes equivalent encoding on the wire.

## `attributes/hx-include.js` — 29 declarations

| Upstream line | Assertion to preserve | S05 semantic discriminator |
| --- | --- | --- |
| 11 | Trigger input includes itself by default. | Self collection plus actual POST value. |
| 24 | Non-GET trigger includes closest form. | Related-form collection. |
| 37 | Form value overrides same-name values outside the form. | Priority FormData replaces the ordinary/include key, rather than appending. |
| 53 | GET does not implicitly include its closest form. | GET/non-GET boundary. |
| 66 | Control inside form is not double-counted. | Processed Element identity. |
| 79 | Distinct same-name trigger/include controls both remain, in order. | Dedup is by control identity, not field name. |
| 95 | Same-name form controls both remain, in order. | Native form collection and repeated pairs. |
| 111 | Explicit parent-form include does not duplicate the trigger control. | Implicit form plus explicit include identity dedup. |
| 126 | External input can be included. | External selector target. |
| 139 | External control plus its form includes that control once. | Cross-target identity dedup. |
| 152 | Checked external checkbox contributes its default value. | Native checked-control behavior. |
| 165 | External file input path completes; the original test explicitly does not assert file transmission. | Preserve the no-error/successful-request claim only; actual file data belongs to C. |
| 177 | External multiple select yields zero, one, then two selected values. | Native select state and repeated values/order. |
| 207 | External multiple select plus form is not duplicated. | Native selected values plus identity dedup. |
| 237 | Multiple external controls are collected. | Selector-list composition. |
| 252 | External form contributes its successful controls. | Form target collection. |
| 269 | `data-hx-*` alias still finds the trigger and includes its value. | Attribute alias handling plus actual POST. |
| 282 | Non-control include target contributes descendant controls. | Descendant `input, textarea, select` expansion. |
| 296 | `closest` extended selector can include ancestor controls. | Existing extended selector helper integration. |
| 311 | `this` extended selector includes the configured owner and descendants. | Owner selection plus descendant expansion. |
| 326 | Composite extended selectors collect all selected owners. | `closest`, `next`, and normal CSS targets compose. |
| 348 | Extended selector between CSS selectors keeps intended order/scope. | Mixed selector parsing without widening adjacent matches. |
| 370 | Nested normal selectors retain precise match scope. | CSS nesting remains delegated to actual selector engine. |
| 394 | Wrapped `next`/`previous` selector lists preserve each selector's boundary. | Extended-query order and nested selector scoping. |
| 418 | Wrapped `closest` selector list returns the closest matching owner. | Extended-query closest boundary. |
| 438 | Child `inherit` expands one parent's include value. | Existing inheritance helper; values from both sources. |
| 456 | Nested `inherit` expands multiple parents. | Recursive inheritance and accumulation. |
| 478 | Inheritance stops at the first ancestor that lacks `inherit`. | Owner-chain boundary, not arbitrary ancestor union. |
| 500 | `inherit` token recognition honors comma/word boundaries. | Exact whole-word inheritance parsing. |

S02's accepted extended query and inheritance substrate is a dependency, not a
reason to replace selector resolution or recast these rows as already tested
for S05 collection. Each body still needs a values/result discriminator; an
HTTP count alone does not establish the asserted selected fields.

## `attributes/hx-params.js` — 5 declarations

| Upstream line | Assertion to preserve | S05 semantic discriminator |
| --- | --- | --- |
| 11 | `none` removes all request parameters. | Actual request has no encoded parameter pairs. |
| 29 | `*` retains all pairs. | Complete expected names and values in request. |
| 47 | Allow-list retains named keys and excludes others. | Whitespace-trimmed name list; values for selected key(s). |
| 65 | `not` list removes named keys and retains other keys. | Exclusion semantics, distinct from allow-list. |
| 83 | `data-hx-params` alias applies the same `not` behavior. | Alias-aware inherited attribute lookup. |

All five are applied after collection with source-specific aliasing. With no
`hx-params` and with `*`, `filterValues` returns the same FormData object; a
`not` list deletes from and returns that same object. `none` and explicit
allow-lists allocate a new FormData. `unfilteredFormData` remains the actual
input to filtering, so it observes `not` deletions but remains separate from
the filtered object for `none` and allow-list. `parameters` and
`unfilteredParameters` are distinct proxy objects even when their underlying
FormData aliases. Verify identity plus readback per branch; do not clone or
assume all filtered/unfiltered values remain independent.

## Public values and retained proxy contract

The two actual public-value declarations in upstream
`test/core/api.js:567–582` and `587–608` are in scope in addition to the 143
primary declaration denominator. The first asserts `htmx.values(form,'post')`
returns the proxy, ordinary `get`, no submitter before click, submitter after a
real button click, removal of a detached clicked submitter, `JSON.stringify`,
and `Object.assign`. The second asserts duplicate-name array reads, undefined
return from the array proxy's `toString`, append-on-`push`, whole-value array
replacement, indexed mutation, nested single-value array normalization, and
`Symbol.toStringTag` read plus ignored write. These are public S05 behavior,
not private API obligations.

Upstream proxy source is `src/htmx.js:4183–4310` and conversion source is
`4180–4187`. Preserve actual FormData identity; the proxy must bind native
methods and symbols to the target; support `ownKeys` and
`getOwnPropertyDescriptor` for `Object.assign`; reject non-string assigned
property keys; append iterable/forEach-like values as repeated entries; JSON
encode non-Blob objects; pass Blob/File through; and retain native string
coercion such as `null` to `"null"`. The current pinned S04 proxy path has no
reflection traps and only partial value coercion, so these are material A
checks, not optional polish.

## Remaining ownership and review boundary

- S05 A: 68 declarations' collector/include/filter semantics, the public
  `htmx.values` contract, FormData/proxy/coercion behavior, and request-visible
  values; all remain unverified until the frozen CC candidate and real root
  evidence are reconciled.
- S05 C: `parameters.js:203,220,231,337,365,392` (config-dependent method
  placement, multipart and file transmission). The external-file
  `hx-include.js:165` body does not assert file bytes.
- API09: exact private caller assertions `htmx._('getInputValues')` and
  `htmx._('urlEncode')`, plus the imperative `htmx.ajax` call at line 392;
  public `htmx.values` and native wire evidence do not silently discharge
  private inspector or imperative-method calls.
- Validation rows and multipart/request-option behaviors remain S05 C; this
  preparatory A map makes no claim about them. Mixed ajax/API/shadow/events
  cases retain the permanent path/line ownership in `artifacts/source-assertion-map.md`.

No test, browser action, package build, or gate was run for this review. This is
static contract preparation on the exact pinned upstream and source only; all
S05 ledger rows remain open.

## B source and assertion preparation

**Status:** body-level source map only; B is not issued to this reviewer for
product acceptance yet. I read all 49 B primary declaration bodies at the same
immutable upstream pin: `hx-vals` 26, `hx-vars` 11, and `hx-headers` 12.
These tests use actual request/wire assertions; no B behavior has been run or
accepted here.

| File:line | Assertion to preserve | Important boundary |
| --- | --- | --- |
| `hx-vals.js:11` | Basic unbraced JSON-style value reaches request. | Default `hx-vals` parses JSON. |
| `hx-vals.js:23` | Braced JSON object reaches request. | Same JSON path with braces. |
| `hx-vals.js:35` | Multiple values reach request; number serializes as text. | Multiple keys and native FormData coercion. |
| `hx-vals.js:48` | `js:` expression can spread an evaluated object. | Evaluation is gated by `allowEval`. |
| `hx-vals.js:65` | Parent value is inherited by request owner. | Nearest-first attribute walk. |
| `hx-vals.js:78` | Child value overrides same-name parent. | Local owner wins; parent fills missing/null keys only. |
| `hx-vals.js:91` | `hx-vals` overrides same-name input. | Evaluated additions override collected controls. |
| `hx-vals.js:104` | `hx-vals` overrides same-name `hx-vars`. | `getExpressionVars` merges vars first, vals second. |
| `hx-vals.js:116` | `javascript:` prefix evaluates expression. | Explicit evaluation prefix. |
| `hx-vals.js:128` | Braced `javascript:` expression evaluates. | Prefix and braces compose. |
| `hx-vals.js:140` | Multiple `javascript:` keys reach request. | Multiple evaluated values and coercion. |
| `hx-vals.js:153` | Parent `javascript:` value is inherited. | Evaluate at the attribute owner. |
| `hx-vals.js:166` | Child `javascript:` value overrides parent. | Nearest-first with local precedence. |
| `hx-vals.js:179` | `javascript:` value overrides input. | Evaluated values merge after collected controls. |
| `hx-vals.js:192` | Object value is JSON string in request. | Object serialization, not generic `[object Object]`. |
| `hx-vals.js:204` | Plain `unset` stops inherited values. | Sentinel stops that attribute's ancestor walk. |
| `hx-vals.js:221` | Braced parent value can be unset. | Same sentinel boundary with parent braces. |
| `hx-vals.js:238` | Multiple parent values can be unset. | No inherited keys leak through. |
| `hx-vals.js:255` | Unsetting `hx-vals` preserves ordinary input value. | Suppress inherited additions, not collector fields. |
| `hx-vals.js:272` | `javascript:` is not evaluated with `allowEval=false`; error event occurs. | Assert actual `htmx:evalDisallowedError` and no evaluated key. |
| `hx-vals.js:295` | `js:` is not evaluated with `allowEval=false`; error event occurs. | Same gate for the alternate prefix. |
| `hx-vals.js:318` | `js:` expression can read the triggering Event. | Request carries the real event; source evaluates with `this` at owner. |
| `hx-vals.js:330` | Event is available after `delay:10ms`. | Preserve actual delayed request/event context; no fake clock or inline JS. |
| `hx-vals.js:344` | Null value reaches request as text `"null"`. | Native FormData coercion. |
| `hx-vals.js:356` | Object value reaches request as JSON text. | JSON conversion before native encoding. |
| `hx-vals.js:368` | `this` denotes the element bearing `hx-vals`. | Owner identity and dataset spread. |
| `hx-vars.js:11` | Basic unbraced `hx-vars` value reaches request. | `hx-vars` evaluates by default. |
| `hx-vars.js:23` | Braced `hx-vars` expression reaches request. | Braced expression path. |
| `hx-vars.js:35` | Multiple `hx-vars` keys reach request. | Multiple evaluated values and coercion. |
| `hx-vars.js:48` | Parent `hx-vars` is inherited. | Nearest-first ancestor walk. |
| `hx-vars.js:61` | Child `hx-vars` overrides parent. | Local value suppresses same-name parent value. |
| `hx-vars.js:74` | `hx-vars` overrides same-name input. | Evaluated values merge after collected controls. |
| `hx-vars.js:87` | Plain `unset` stops inherited vars. | Sentinel blocks ancestor walk. |
| `hx-vars.js:104` | Braced vars can be unset. | Same sentinel boundary. |
| `hx-vars.js:121` | Multiple vars can be unset. | No inherited keys leak through. |
| `hx-vars.js:138` | Unsetting child vars retains ordinary input. | Suppress inherited vars without erasing collector fields. |
| `hx-vars.js:155` | With `allowEval=false`, no evaluated value is sent and eval-disallowed event is observed. | Body uses a `javascript:` `hx-vals` expression in the vars suite; preserve the literal body and actual error event, do not relabel as an `hx-vars` expression. |
| `hx-headers.js:11` | Basic unbraced JSON header is sent. | Custom header, no default HX-header overwrite claim. |
| `hx-headers.js:22` | Braced JSON header is sent. | JSON parse branch. |
| `hx-headers.js:33` | Multiple headers are sent. | Multiple values. |
| `hx-headers.js:45` | Parent header is inherited. | Nearest-first attribute walk. |
| `hx-headers.js:57` | Child header overrides parent custom header. | Local value wins same-name inherited custom header. |
| `hx-headers.js:69` | Custom header overrides input value. | Header channel, separate from parameter collector. |
| `hx-headers.js:81` | `javascript:` header evaluates. | Evaluation prefix and real XHR header. |
| `hx-headers.js:92` | Braced `javascript:` header evaluates. | Prefix plus braces. |
| `hx-headers.js:103` | Multiple evaluated headers are sent. | Multiple values and real XHR headers. |
| `hx-headers.js:115` | Parent evaluated header is inherited. | Parent owner evaluation. |
| `hx-headers.js:127` | Child evaluated header overrides parent. | Nearest-first evaluated value precedence. |
| `hx-headers.js:139` | Evaluated header overrides same-name input value. | Header and parameter channels stay distinct. |

Upstream source contract: `getValuesForElement` (`src/htmx.js:3971–4013`)
walks the owner then ancestors, merges a value only when the current map entry
is null/missing, and returns `null` immediately at `unset`. `hx-vars` calls it
with evaluation as the default; `hx-vals` and `hx-headers` default to JSON,
with `js:`/`javascript:` opting into evaluation. Dynamic vars/vals receive the
actual triggering Event and call expressions with `this` bound to the element
that owns the attribute. `getExpressionVars` (`4038–4060`) merges vars before
vals, so vals wins collisions. Object conversion then JSON-encodes non-Blob
objects and uses FormData's native string coercion for null.

`getHeaders` (`3750–3764`) prepopulates five request headers before applying
`hx-headers`. Since `getValuesForElement` only assigns missing/null map keys,
an attribute may add a custom header and inherit/override custom ancestors, but
does not overwrite a non-null prefilled HX header. Do not translate the custom
header override cases into a blanket rule that `hx-headers` overrides
`HX-Request`, `HX-Trigger`, `HX-Trigger-Name`, `HX-Target`, or
`HX-Current-URL`. The request path later passes header values through
`safelySetHeaderValue` (`4065–4078`, used at 4600): null is skipped; a native
header-setting exception triggers URI-encoded fallback plus the
`-URI-AutoEncoded: true` companion. Keep any such fallback claim tied to
actual benign native evidence.

Mixed method boundary: `hx-vals.js:272,295` and `hx-vars.js:155` assert both
the value behavior and the actual `htmx:evalDisallowedError` event. Their
source uses `htmx.on/off` to install/remove the listener; native event
observation can establish the S05 event semantics, but does not silently close
the exact public `htmx.on/off` method assertions owned by API09. B remains
unaccepted until all 49 declarations and any mixed owners have exact evidence.

## C source and assertion preparation

**Status:** preparatory source/contract map, not a C implementation review or
acceptance. The C population is 26 declarations: validation 15, confirm 7,
prompt 2, request 2, plus the six carried parameters assertions documented
above. No C behavior has been executed here.

| File:line | Assertion to preserve | Scope/evidence boundary |
| --- | --- | --- |
| `validation.js:11` | Required empty form blocks request; a valid value then swaps. | Use source `hx-trigger="click"` so the library validation path runs; record zero then one real request and both DOM states. |
| `validation.js:28` | `novalidate` skips library validation and request proceeds. | Native click-triggered request. |
| `validation.js:41` | Invalid form does not block an indirect child-button request. | Distinguish direct form submission from button-owned request. |
| `validation.js:55` | `formnovalidate` submitter skips validation. | Retain real submitter and native form-associated behavior. |
| `validation.js:69` | Pattern-invalid value blocks; valid matching value proceeds. | Actual `ValidityState`/request/DOM transitions. |
| `validation.js:87` | `setCustomValidity` error blocks; clearing it permits request. | Native validity API. |
| `validation.js:105` | Custom validity is checked on unticked checkbox. | Form-element validation is not reduced to successful-control inclusion. |
| `validation.js:123` | Custom validity is checked on unselected radio group. | Same control-validation distinction. |
| `validation.js:141` | Validation event handler can set custom validity and block until value changes. | Exact `_hyperscript` host method stays API09 if not executed; native validation/event semantics remain C. |
| `validation.js:161` | `htmx:validation:failed` fires on invalid control. | Assert real event and no request. Exact `htmx.on/off` method calls remain API09. |
| `validation.js:179` | With reporting enabled, first invalid control is focused and browser reports validity. | Real focus baseline and native validity UI/state; exact `htmx.on/off` caller remains API09. |
| `validation.js:201` | With reporting disabled, no focus/reporting occurs. | Assert against actual pre-run `activeElement`, not assumed BODY; exact `htmx.on/off` caller remains API09. |
| `validation.js:222` | Preventing `validation:failed` suppresses reportValidity/focus. | Real cancelable event and native focus result; exact `htmx.on/off` caller remains API09. |
| `validation.js:245` | `validation:halted` contains one actual error with control identity and `valueMissing`. | Error payload after configRequest and before request send; exact `htmx.on/off` caller remains API09. |
| `validation.js:265` | `hx-validate=true` validates a single input: invalid pattern values do not swap, valid does. | Single-owner validation is distinct from form submission. |
| `hx-confirm.js:14` | Accepted native confirm allows request and response swap. | Original test stubs `window.confirm`; acceptance evidence must use a real native dialog, not that stub. |
| `hx-confirm.js:24` | Cancelled native confirm prevents request and leaves content unchanged. | Real dialog cancel plus attributable zero origin requests. |
| `hx-confirm.js:34` | Confirm text is the `hx-confirm` value. | Observe native dialog text/action. |
| `hx-confirm.js:44` | `htmx:confirm` listener can prevent default and call `issueRequest()`; built-in confirm still occurs. | Preserve callback/order semantics; exact `htmx.on/off` caller remains API09. |
| `hx-confirm.js:58` | `htmx:confirm` detail carries the question. | Real event detail scalar; exact `htmx.on/off` caller remains API09. |
| `hx-confirm.js:71` | `issueRequest(true)` skips built-in confirm and request proceeds. | Distinguish explicit skip from cancel; exact `htmx.on/off` caller remains API09. |
| `hx-confirm.js:89` | Confirm event fires without `hx-confirm`, with `question: null`; handler may issue request without opening confirm. | Event-without-attribute case; exact `htmx.on/off` caller remains API09. |
| `hx-prompt.js:11` | Accepted prompt response is sent in `HX-Prompt`. | Original test replaces `window.prompt`; native prompt evidence required. |
| `hx-prompt.js:25` | Cancel (`null`) prevents request and leaves content unchanged. | Real dialog cancel plus attributable zero request. Empty string acceptance remains source behavior but is not an extra declaration here. |
| `hx-request.js:11` | Short `hx-request` timeout emits timeout and leaves target unchanged. | Original external URL is not to be replayed. Use a benign controlled local delayed HTTP response; timeout lifecycle ownership is shared with Arc03 Slice06. Exact `htmx.on` caller remains API09. |
| `hx-request.js:28` | `noHeaders` omits htmx's `HX-Request` header while request still completes. | Browser-managed transport headers are separate from htmx-authored headers. |

The validation call chain is `getInputValues` → `processInputValue` →
`validateElement` (`src/htmx.js:3575–3652`). Direct form validation is enabled
when `noValidate` is false, or for an owner with `hx-validate="true"`; a
tracked submitter with `formNoValidate` disables that path. Form processing
validates `form.elements`, including unchecked controls that are not successful
values. For each `willValidate` element, source emits `htmx:validation:validate`
before `checkValidity`; failure emits cancelable `htmx:validation:failed`, and
`reportValidity` is invoked only for the first collected failure, when that
failure's event is not prevented and reporting is configured. Once collected,
even a prevented first failure prevents a later failure from invoking
`reportValidity`. Errors are collected; after `configRequest`, nonempty errors emit
`htmx:validation:halted` and prevent XHR send. This is why the original
click-triggered form cases must remain library-owned, while cases specifically
about normal form-associated submit controls retain real browser submission
semantics.

Request-option source uses `getValuesForElement(elt, 'hx-request')` and then
`requestAttrValues.noHeaders`; timeout/credentials use source `||` precedence
before assigning native XHR properties. The original 1 ms timeout declaration
points at `https://hypermedia.systems`; do not contact that endpoint. A local
real HTTP response held past the timeout can establish the authorized benign
equivalent while the lifecycle event/DOM/zero-swap is observed; full timeout
coordination remains Arc03 Slice06.

All confirmation and prompt behavior is inside `issueAjaxRequest`, but its
stages straddle the request lock. `htmx:confirm` is fired before sync/request
lock setup and occurs even with no question. The native prompt and built-in
confirm run after the lock is established. Cancellation is distinct from
calling `issueRequest`, and `issueRequest(true)` bypasses only the built-in
confirm on the recursive call.
The native prompt response `null` cancels; an accepted empty string is not
null and remains a valid prompt result. Both prompt/confirm handling and their
request/event outcomes need genuine browser dialogs for S05 evidence. Original
Sinon stubs/function replacement are source test mechanisms, not acceptable
native evidence.

For carried `parameters.js:203,220,231`, preserve the contextual sequence
recorded above. In addition, native XHR drops GET/HEAD request bodies, so the
upstream mocked GET-body assertion at 203 cannot be claimed as browser wire
evidence. Preserve the source/config distinction and any actual browser
limitation rather than synthesizing a request body. For multipart at
`parameters.js:337,365`, use real selected `File` objects and inspect the real
origin request's form data: test a named file's content/name and omitted
blank-name file. htmx does not author a multipart `Content-Type`; the browser
adds its own boundary on the wire. `parameters.js:392` has the same native file
semantic but calls imperative `htmx.ajax`, whose exact caller belongs API09.

All C cases and the full 143-primary/mixed map remain open. The report records
source obligations and carry boundaries only; it adds no test, browser, or
external-request evidence.

## Interim A implementation-shape review

At immutable A source commit `72bf93691f4ca4729b7dcc18b3eeab529977137d`,
the new `should-include-input` read the raw `name` attribute and lowercased the
type property, while pinned upstream `shouldInclude` reads the native `name`
and `type` properties directly (`src/htmx.js:3505–3517`). This was a concrete
source-fidelity difference that could diverge for controls whose native
properties differ from attribute reads; no separate native mismatch was
claimed. The exact successor
`4e8c1e27f54aa4cb4a2510c00fa5572bd3fba58` changes those two eligibility reads
to `element:name` and `element:type`, retaining raw-attribute reads when
appending values; that resolves this bounded source finding. Preserve upstream's
literal `tagName` comparisons for image/reset/file as written—do not substitute
type-based checks.

Static inspection of `4e8c` confirms the planned A shape: ordinary and priority
FormData are distinct, related form is processed first for non-GET, identity
dedup and source-order override use the donor's keys/entries, the existing
extended include query path adds non-form descendants, and filter aliasing
matches the issued iteration01 correction. Config receives distinct proxy
objects even when their underlying FormData aliases; `htmx.values` uses the
same collector and defaults a falsy verb to `post`. Validation is explicitly
not performed by this A collector yet (`validate=false`); that remains C. This
is source review only, not a test, package/gate result, native behavior pass,
or S05 row acceptance. Any package claim for `72bf` does not transfer across
the later runtime change without the root's exact-candidate verification.

## Bounded A smoke review: exact297

On exact source successor `297cce3e16870555307fa65ba00031abd739bf1e`, the
fixture-only runner/server delta from `58e5d2c4d1b0cc67ee182db8099be38a13121f1e`
aligns the receiver key to `params-65` and waits for the swapped `accepted`
response before making a fresh count/history read. The sealed native receipt
`38dfc2e6c142becbb87d6a18e7a689787efe999d1b6be3784d37e63a25c9a181` records
three real in-app modes, six smoke checks per mode, the exact POST body, the
actual response DOM, and one completed receiver record per mode. This is
bounded smoke evidence only; it accepts no A declaration or S05 ledger row.

The package build/consumer and exact repository gates in that receipt apply to
product inputs at `58e5` (and the separately named earlier `72bf` pin), not to
the `297` fixture itself. Full A proxy/filter/include/form/submission coverage,
B and C, mixed cases, and final exact gates remain open.

## Independent bounded review: expanded A/B packet

I reviewed the sealed root receipt at SHA256
`d150881802791fa9e572095a1e2f6e56b9c81f2df7cf07a98d2693f533ad8be2` for
exact fixture successor `2d1b968d59fe4bcfb607debe0c83f62d18f7128a`. The 22
checks in each upstream, ESM and classic run are supported by the recorded
row vectors, 54 receiver histories, exact POST bodies, response DOMs, and
terminal zero-key reads. The API567 witness uses a processed ordinary form
and a real type=button click rather than the source test's hx-post form and
submit-type button. Pinned upstream processes forms and tracks clicks on
button descendants, so the observed public-values sequence is source-grounded;
this remains an adapted public API witness, not the identical original form
composition or a request from that API567 form.

The `include-24` row now has its own non-GET POST owner inside a form with a
sibling control; its `i1=test` body and swapped response are separate from the
external-selector, closest, `this`, and inherited-include value witnesses.
The seven named B request cases record the intended body/header separation and
local-versus-parent precedence. The packet supports bounded smoke acceptance
for these witnessed behaviors only; it does not close all 68 A or 49 B
declarations or any whole S05 ledger row.

Package/manifest/graph evidence and stock gates are pinned to product inputs
at `6c8357c7` and `ee161bad`; those inputs match the product used in the
`2d1b968d` fixture run. They are not exact fixture gates for `2d1b968d`.
Validation, multipart, options, dialogs, remaining A/B declarations, mixed
cases and final exact gates remain open.

## Independent finite C1 review: exact1429

I reconciled the corrected fixture commit
`1429f94103d9eca22afb4cffcf1a0010694c53e4` with the sealed root receipt at
SHA256
`657192f84ae1595bf8c99f58b1e32d9da27b3393632b8de819ff2976b67b7491`. The
one-line `daff71b8` successor matches the upstream default-submit
`formnovalidate` body. The earlier upstream 24/25 result remains recorded as a
real failed fixture attempt; the corrected upstream-first run and packaged ESM
and classic runs each show 25/25.

The sealed packet records 57 mode-qualified receiver keys zero before each
run and 57 terminal histories per mode; 17 real sends per mode (14 POST, one
GET, two DELETE); actual validity and halted details; the native
formnovalidate POST and response swap; real multipart file fields and browser
boundaries; XHR option values and noHeaders behavior; method placement; and
byte-identical served assets. Root's exact1429 absent-dist suite and canonical
Make both pass with 1,662 tests, 76 steps, and 482 documentation tests under
`make check`. Product/package evidence at `0d15c309` applies because the
1429 change is fixture-only; the final gate results are exact1429.

This is finite C1 evidence, not full S05 acceptance. All six ledger rows remain
open:

- RV-01 and RV-02 still require the full A collector, include, submitter,
  filtering, proxy/coercion, mixed and multipart assertion walk.
- RV-03 still requires the remaining B inheritance, Event/`this`, `allowEval`,
  and header cases.
- RV-04 has this finite validation/options/multipart packet, but C2 native
  prompt behavior remains unverified because the in-app host reports
  `prompt() is not supported`; confirmation evidence does not substitute for
  prompt acceptance. The generic timeout lifecycle remains Slice06-owned.
- RV-05 still requires the complete 143-declaration and shared/mixed assertion
  reconciliation, including retained API09 caller boundaries.
- RV-06 still requires final exact package, regression and repository gates
  after the remaining authorized work.

No whole ledger row or the S05 slice is accepted by this finite packet.

### Receiver count correction

In the preceding finite-C1 section, “57 terminal histories per mode” should
read 57 total mode-qualified receiver keys and terminal reads across all three
modes, 19 per mode. The receipt records 57 initial-zero reads plus 57 terminal
reads total. The 17 sends per mode remain correct.

## C2 source review and remaining A/B census

I inspected the exact product diff at `4d3cca7aba5a88c2a0b23488155bdf72a0160d22`
against issued iteration07 and pinned upstream. The frozen request route emits
`htmx:confirm` before native dialogs, closes `issueRequest` over the actual
request values and Event, re-enters without a second confirm event, and honors
its `skipConfirmation` Boolean. It then handles native prompt cancellation or
accepted empty text, followed by native confirmation, before headers and value
collection. `HX-Prompt` is added after `hx-headers` when the response is not
undefined, including an accepted empty string. I found no source mismatch in
this path. This is source review only; native prompt remains gated on root's
approved prompt-capable reference proof and candidate run. Sync/queue behavior
remains Slice06; exact `htmx.on/off` caller coverage remains API09.

The 22-check packet at exact `2d1b968d` has declared A witness keys for
`parameters.js:12,18,68,75`, `hx-params.js:65`, and
`hx-include.js:24,296,311,438`; the external-form repeated-value check is a
supplemental selector witness. The separate C1 packet observes native
`parameters.js:203,220,231,337,365` behavior, with the native GET body limit at
203 kept distinct from the original mocked-body assertion. The B packet has
seven declared keys: `hx-vals.js:11,78,91`, `hx-vars.js:11`, and
`hx-headers.js:11,57,69`. API567/587 are additional public-value witnesses,
outside the 143 primary denominator; API567 uses the documented processed
plain-form/type=button adaptation. None of these bounded packets closes RV-01,
RV-02, or RV-03.

The remaining primary declaration IDs without a dedicated A/B witness key in
the 2d1b packet are:

| Source file | Remaining primary lines | Unexecuted discriminators to retain |
| --- | --- | --- |
| `core/parameters.js` | 24, 32, 40, 47, 54, 61, 82, 88, 96, 104, 112, 120, 127, 144, 161, 173, 185, 193, 203, 220, 231, 247, 254, 284, 292, 300, 318, 337, 365, 392 | Empty repeated values; include/form order and dedup; focused submit-button and submit-input values; focus-within/out clearing; nested-child click; actual GET query and POST order; disabled-fieldset and real form-associated `formdata`; null and URLSearchParams proxy coercion. C1 separately records 203/220/231/337/365; preserve 203's native GET-body limitation and API09 ownership at 392. |
| `attributes/hx-include.js` | 11, 37, 53, 66, 79, 95, 111, 126, 139, 152, 165, 177, 207, 237, 252, 269, 282, 326, 348, 370, 394, 418, 456, 478, 500 | Self inclusion, GET boundary, same-name form priority, control-identity dedup, external controls/checkbox/file/select, aliases and descendants; composite/nested/wrapped selector boundaries; nested inheritance and exact token/ancestor-stop behavior. Line165 asserts request completion, not file transmission. |
| `attributes/hx-params.js` | 11, 29, 47, 83 | `none`, `*`, allow-list and `data-hx-params`; retain filter-specific alias/identity and complete wire values. |
| `attributes/hx-vals.js` | 23, 35, 48, 65, 104, 116, 128, 140, 153, 166, 179, 192, 204, 221, 238, 255, 272, 295, 318, 330, 344, 356, 368 | Braced/multiple/object coercion; js/javascript evaluation and allowEval events; inheritance/unset; precedence against vars/inputs; real Event and delayed Event; null/object conversion and `this` owner. |
| `attributes/hx-vars.js` | 23, 35, 48, 61, 74, 87, 104, 121, 138, 155 | Braced/multiple values, inheritance/unset, input precedence and the literal `hx-vals` evaluation-error body in the vars suite. |
| `attributes/hx-headers.js` | 22, 33, 45, 81, 92, 103, 115, 127, 139 | Braced/multiple values, inheritance, event evaluation and separation from parameter values; retain the five non-null prefilled HX header values. |

These line lists are declaration-level remainder pointers, not counts of all
nested assertions. For full body reconciliation, also retain mixed
`core/events.js:29,96,115` config mutation, `134` actual SubmitEvent submitter,
`551` injected error, `570/589` cancellation, and `670` confirm callback; mixed
`core/ajax.js:368,400,432,472,498,574,816,1021,1038,1055,1072,1089,1106,
1123,1150,1177,1197,1217,1238,1259,1281,1295,1324,1342`; mixed
`core/shadowdom.js:430,462,494,534,560,850,1039,1056,1073,1090,1107,1124,
1141,1168,1195,1215,1235,1257,1271`; and `attributes/hx-get.js:11–140`
path/cache assertions. The current direct A/B request witnesses do not stand in
for these form, submitter, associated-control, reset, boosted SubmitEvent,
ShadowRoot or cache-busting bodies. Core headers14/24/34/44 request fields are
seen on selected B packets; response-header and history behavior remain their
07/08 owners.

Keep exact private `htmx._('getInputValues')` and `htmx._('urlEncode')`,
imperative `htmx.ajax` at parameters392, and exact `htmx.on/off` callers under
API09 even when public values, real wire data, or native listeners establish
related behavior. Core events570/589 request cancellation/lock aftermath remain
Slice06. Do not send the original external URL from `hx-request.js:11`; a
benign local timeout path belongs to Slice06 and cannot claim the original
external stimulus. Native GET dropping its body cannot satisfy the original
mocked-XHR body assertion. No replacement harness or synthetic browser behavior
is evidence for these cases.

## Bounded C2 confirmation verdict at exact b8c2fc9

I independently reviewed the latest sealed root receipt at SHA256
`6566c020083572b61eab1dae013cbb6e4585c53f87f98e7dfb82a5aee27ea344`
against source fixture `b8c2fc92c2770f9393381104c924b20fd734e6bf` and its
upstream source-body mapping. All seven confirmation cases reached their
expected terminal state in upstream, ESM and classic (21/21 mode-qualified
cases). Each mode recorded five real dialog handles with the prescribed
accept/dismiss action and two controls completed without a dialog. Across the
three modes, all 33 initial receiver keys were zero and all 33 terminal keys
were read. There were 12 real GETs total (four per mode), nine activated
confirmation controls with zero requests, and 12 unvisited prompt keys with
zero requests.

The five dialog outcomes were: accept the basic confirmation and the
`issueRequest()` handler case; dismiss cancellation, question-text and
confirmation-event-question cases. Skip-native and no-attribute each completed
without a modal and made one GET. The handler-issue response/swap is explicitly
an additional observed branch: the original declaration asserts that native
confirmation was called, not that its accepted response was swapped. The
no-attribute request retained its authored `HX-Prompt` value. Each GET had the
expected case path/query, empty body, `HX-Request: true`, matching trigger and
target, and actual response. Receipt fields matched across modes apart from
the expected mode/run-specific URL values. Root independently re-read the nine
served asset bodies against their reviewed hashes. Raw manifests and histories
remain at `/private/tmp/lykn-p09-s05-confirm.YuNSdd/`.

The fresh pinned-upstream in-app prompt check at 2026-12-15 22:07:34 UTC
reported `Error: prompt() is not supported.` There was no prompt dialog, the
page remained pending, and the origin history stayed zero. This is an observed
host limitation, not a prompt parity result. No candidate prompt action was
performed. The prior outside-browser exception is superseded by the Operator's
in-app-only direction. Confirmation evidence does not close the prompt cases
or RV-04.

Root's exact b8 absent-dist `make test-suite` retry exited 0 with 1,662 tests
and 76 steps; canonical `make check` exited 0 with the same suite plus 482
documentation tests. The initial absent-dist run in the restricted sandbox is
retained: it failed with 15 `EPERM` I/O errors while compiling Rust test
fixtures. The approved native rerun and canonical check logs are
`/private/tmp/lykn-p09-s05-confirm.YuNSdd/b8c2fc92-no-dist-test-suite-native.log`
and `/private/tmp/lykn-p09-s05-confirm.YuNSdd/b8c2fc92-make-check.log`; the
initial failure remains in `b8c2fc92-no-dist-test-suite.log`.

This accepts only the bounded confirmation evidence. Native prompt remains
unsupported in the in-app host, B49 plus three cache-buster cases remain
prepared/active work, and all six RV rows and full S05 reconciliation remain
open.

## Bounded B08 expression, header and cache-control verdict

I independently reconciled exact fixture commit
`1e1c932d4519bd885a925e758b5c2fefdc0b8442` and the current root receipt at
SHA256
`5fda1bef7d74da02df746745164857629faec377daa05e9b2702ffb4d316052b`.
The fixture adds five Lykn files to product pin
`f417026e1d07245e9d16c6db7d3b95260e7d1348`; the only product changes are the
previously reviewed runtime/README pair. Case rows cover all 26 hx-vals, 11
hx-vars and 12 hx-headers declarations, plus hx-get 88/105/122. The explicit
source exception at `hx-vars.js:155` retains its authored hx-vals JavaScript
expression; `hx-vals.js:368` only adds its source `data-i1` value. Delayed
`hx-vals.js:330` retains the literal 10ms click trigger and checks the actual
triggering Event identity/target and configRequest cancellation. The
allowEval-disabled values rows are 272 and 295, plus the source `hx-vars.js:155`
row. All unset, inherited, local override, input precedence, object/null
coercion and expression-owner cases are present in the immutable table.

The header-input rows 69 and139 correctly expect body `i1=test` and custom
header `i1=best`. The other ten header cases expect an empty body. All cases
compare the complete parsed body-pair sequence; header cases separately compare
the expected custom headers. The three GET controls check a bodyless request
and absent/`true`/`foo` cache-buster values. The reviewed source change applies
the exact raw `get` cache-buster after filtering and moves empty-path fallback
after collection. No source-order discrepancy was found.

The root receipt records one trusted Run and 52 authored DOM clicks per mode,
upstream first followed by ESM and classic. All three pages show 52/52 source
cases and matching vectors apart from seven initial receiver-URL strings. The
root directly read 156 initial zero keys and 156 terminal histories; each
mode had 48 POSTs and three GETs, with only delayed `vals330` at zero, for 153
real requests total. It separately verified the actual method on every key.
That separate history crosswalk matters: although the runner captures
`actualMethod`, the inline `state:passed` predicate does not test it. The
complete root-side per-key history evidence supplies the method check; I do not
count the UI predicate alone as proving the POST/GET split. Each of the nine
served assets remained byte-identical after the runs. The three expected
eval-disallowed events per mode were observed; upstream emitted the three
expected diagnostic messages and packaged ESM/classic emitted none.

The actual package and graph proof is retained from exact product pin
`f417026e`: generated-manifest consumer, no-import control, core graph and
staged browser IIFE passed, and the fixture-free stage was separate. The root
confirmed the fixture's served runtime and adapter bytes matched those product
outputs. Exact `1e1c` absent-dist `make test-suite` exited 0 with 1,662 tests
and 76 steps; canonical `make check` exited 0 with the same suite plus 482
documentation tests. Logs are
`/private/tmp/lykn-p09-s05-confirm.YuNSdd/1e1c932d/no-dist-test-suite.log`
and `/private/tmp/lykn-p09-s05-confirm.YuNSdd/1e1c932d/make-check.log`.

This is bounded B08 evidence only. It does not close all 49 B declarations,
any full RV row, or S05. The original `hx-headers` method bodies, A/include,
C validation/options/multipart/dialogs, mixed native cases, prompt limitation,
API09 caller obligations, and final full-slice reconciliation remain explicit.

## Bounded A09 collector, filter, and public values verdict

I independently reviewed the one-run correction at exact source
`2ad18a45f4d2a25017363bd51ec84a12d45a6ee8` and the sealed root receipt at
SHA256
`66965a65b3c8371b6586820efb2306d6eff2b2a54950daa093c3e5b99a0060f1`.
The earlier exact `2a45f2eaf6b26fd667a3efc715aeaf2e035b135a` upstream run remains
31/37: its five parameter-filter cases and absent-filter control all sent empty
POST bodies because the runner cleared `output.textContent` when `output` was
also the source form, deleting its input controls. That is a fixture defect,
not a product discrepancy; the earlier candidate modes were not navigated.

The authorized correction changed only `runner.lykn`. It clears the response
node only when it is not the request owner, and observes the native named
control counts before the guard and immediately before click. The five filter
forms retained three controls at both points; the absent-filter form retained
one. Other `run-request` call sites use a disjoint response node. I found the
guard and added control-count predicates source-faithful, with no change to the
original body, identity, or completion assertions.

The corrected run completed all 37 subjects in upstream, packaged ESM and
classic (111/111 mode-qualified checks), with equal case vectors after
normalizing only mode/run URL values and no browser warnings or errors. It
used one trusted Run and 15 programmatic clicks plus six focus calls per mode.
The five filter bodies and absent-filter body matched their source values;
the two `not i1, i3` cases now read both excluded names as null through the
aliased filtered/unfiltered FormData references. The absent, wildcard and
exclude paths retained native reference aliasing, while `none` and allow-list
used a new filtered FormData; all six kept distinct parameter proxies. API567
captured public `htmx.values` before click, after the actual submitter click,
and after removal synchronously before its first await; the actual POST body
was `t1=textValue&b1=buttonValue`. API587 observed the nested repeat-value
proxy, retained indexed proxy, fresh read, undefined mutator returns and
unchanged FormData symbol tag. Native forwarding observed the third-argument
Blob/File names, MIME types, sizes and text, plus the native `forEach` callback
value, key and FormData argument.

Root independently read all 111 initial zero keys and 111 terminal histories.
Each mode recorded 12 POSTs and three GETs: 15 requests per mode, 45 total.
The active keys were the six filter/control requests, four ordered encoder
requests, nested submitter GET, parameters193 GET, parameters300 GET,
parameters318 POST and API567 POST. The other 25 getter-only keys per mode
remained zero (75 total). Root confirmed all nine served assets stayed
byte-identical. The served runner SHA256 was
`e4cf633dd96eb9d50c35943ccc82fee2f64669f8d4be55291bea4187ed74ca37`; the
raw snapshots and asset histories are under
`/private/tmp/lykn-p09-s05-confirm.YuNSdd/a09-retry/`.

This packet accounts for 39 primary declaration pointers: 28 executed
`core/parameters.js` subjects (12, 18, 24, 32, 40, 47, 54, 61, 68, 75, 82,
88, 96, 104, 112, 120, 127, 144, 161, 173, 185, 193, 247, 254, 284, 292,
300, 318) and all five `attributes/hx-params.js` subjects (11, 29, 47, 65,
83). It also records the two public `htmx.values` subjects and two controls.
The six retained parameter pointers are 203, 220, 231, 337, 365 and 392;
203's mocked GET-body assertion is not native wire evidence, and exact
imperative `htmx.ajax` caller coverage at 392 remains API09. Exact private
`getInputValues` and `urlEncode` calls likewise remain API09 even where public
values and real wire behavior cover related semantics.

The package evidence transfers from exact product pin `f417026e` because the
runtime/config/package inputs are unchanged, and root verified the served
product assets against that pin. Exact `2a45` absent-dist `make test-suite`
and canonical `make check` both exited 0 with 1,662 tests and 76 steps; the
combined check also ran 482 documentation tests. The primary receipt retains
the exact logs. This accepts only bounded A09 evidence. Include29, remaining
values/headers and mixed bodies, C validation/options/multipart and prompt
limitation, API09 callers, shared06 behavior, all six RV rows, and final full
S05 reconciliation remain open.
