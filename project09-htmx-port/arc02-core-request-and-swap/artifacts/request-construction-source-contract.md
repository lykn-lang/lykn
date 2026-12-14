# Ordinary request construction: upstream preparation

This is independent Luna 6/high source preparation tendered to CDC during
Slice01 implementation on 2026-12-14. It is neither a candidate execution
receipt nor Slice02 acceptance. Source references below are immutable
`fa978b24e75fb03c137bf2cdae4fef0e711cf8a1:src/htmx.js` from the Arc01
upstream checkout. No mutable product implementation was inspected for this
preparation. The request engine remains actual `lib/htmx`, not this fixture.

## Native forms and values

Forms default to `submit`; forms and associated submit controls register button
tracking. Click/focusin remembers a submitter and focusout clears it
(2381–2399, 2873–2937, 3019–3026). A form submission cancels native navigation
before the declared verb issues the request (2489–2509, 2574–2584, 2723–2743).
The remembered submitter's raw `formaction` and `formmethod` override the
declared path/verb; unsupported formmethod returns without sending
(4347–4364). This is not merely reading SubmitEvent.submitter.

Ordinary inclusion omits unnamed/empty-name, disabled and disabled-fieldset
controls, button/submit/image/reset/file types, and unchecked checkbox/radio
controls (3505–3519). Multiple select retains selected options (3556–3566).
Actual FormData(form) provides browser form traversal and repeated entries;
arrays/repeated values are appended rather than collapsed (3525–3532,
3575–3608). Non-GET requests include the related form. The remembered
submitter's name/value enters priority data, which overrides ordinary data
(3656–3706). Fixtures must preserve multiplicity in their actual network
observations. Extended include/params/vals/vars and full validation remain
Arc03/full-core obligations.

## URL, body and headers

Default methodsThatUseUrlParams is get/delete (235). FormData pairs are
encoded with encodeURIComponent for each name and value, preserving repeated
entries (3715–3737). URL-mode requests append to an existing query, remove the
fragment while constructing the request path and send null body
(4562–4581, 4693–4695). POST/PUT/PATCH default to URLencoded body. Non-GET,
including DELETE, adds application/x-www-form-urlencoded Content-Type unless
the multipart path applies (4482–4486, 3875–3903). Multipart is outside the
initial ordinary URLencoded matrix. XHR opens the uppercase verb
asynchronously, with text/html MIME override (4590–4593).

Default headers are HX-Request=true, HX-Trigger=id, HX-Trigger-Name=name,
HX-Target=target id and HX-Current-URL=location.href (3750–3767). Their real
presence/absence and values must be observed by the receiving HTTP server.

## Mutable request events and cancellation

configRequest receives the requestConfig object itself, including path, verb,
headers, parameters/FormData proxy, formData, target and triggering event
(4522–4539). triggerEvent adds detail.elt and passes the same detail reference
to CustomEvent (3098–3101, 3156–3179). After dispatch, the engine explicitly
copies path, verb, headers, parameters, errors and useUrlParams into locals
(4541–4559). Later XHR setup also reads withCredentials and timeout directly
from requestConfig; the local-copy list is not exhaustive mutation consumption.
Claims of mutable support must be limited to implemented and tested fields.

beforeRequest and beforeSend receive the same responseInfo object with the
live XHR (4604–4618, 4674, 4693). Canceling beforeRequest stops before send;
beforeSend's return is ignored and send still runs (4674–4678, 4693–4695).
The selected ordering is configRequest, XHR open/header setup, beforeRequest,
indicator/disable/progress setup, beforeSend, send. XHR progress event details
are separately only lengthComputable/loaded/total (4682–4691); they must not be
misreported as the responseInfo object.

## Status and post-response cancellation

Default response handling is 204 no swap/nonerror, other 2xx/3xx swap, and
4xx/5xx no swap/error; unmatched statuses default to no swap (264–268,
4791–4816). beforeSwap still runs when shouldSwap is false. Canceling it
returns before the later error/success flags and responseError dispatch
(4919–4947, 5018–5021). Normal onload still emits afterRequest/afterOnLoad
after the response handler returns (4620–4629). A beforeRequest cancellation
has zero server requests; beforeSwap cancellation occurs after a real request.

## Proportionate genuine-browser matrix for Slice02 planning

This matrix is proposed preparation. Slice01 must be accepted before Slice02
execution is opened; the next issued plan/prompt freezes its actual denominator.

- Native POST form: text, duplicate names, checked/unchecked checkbox/radio,
  disabled controls/fieldset and multiple select, then a named submitter with
  formaction/formmethod. Observe exact method/path/body and HX headers.
- GET form with an existing query: preserve repeated query pairs and null body.
- PUT/PATCH URLencoded bodies and DELETE query: one real request each and
  the default non-GET Content-Type behavior.
- Mutable configRequest path/header/parameter and representative method or
  URL-mode changes: real HTTP receipt reflects the reread configuration.
  Preserve beforeRequest/beforeSend live-XHR and detail identity.
- Fresh request cancellation cases: configRequest/beforeRequest prevented
  means no server request; beforeSend prevented still sends.
- Real 200/204/404 responses and canceled-beforeSwap 404: distinguish DOM
  swap, outcome flags, responseError and completion observations.

Required substrate is an actual frozen browser entry, same-origin real HTTP
receiver recording method/URL/headers/body and serving controlled responses,
and native in-app form interaction. No fake XHR/DOM, synthetic activation,
fixture replacement request engine, or upstream mocked suite may establish
these outcomes. Root owns the real in-app surface. No hard compiler/package
blocker is asserted by this static preparation.
