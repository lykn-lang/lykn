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
