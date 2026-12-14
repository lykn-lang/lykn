# Request event member and identity checklist

Independent Luna6/high source packet tendered during Slice01 review, transcribed
by CDC for Slice02. This is immutable-source preparation, not execution evidence.
Upstream pin is `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`, source
`src/htmx.esm.d.ts:67–138` and `src/htmx.js:4320–4345,4482–4560,
4604–4618,4921–4947`. Declaration types alone do not override actual undefined
runtime values. No mutable product inspection contributed to this packet.

## Request configuration

configRequest detail is requestConfig itself; triggerEvent sets its elt before
dispatch. Exact declared/source keys are boosted, useUrlParams, formData,
parameters, unfilteredFormData, unfilteredParameters, headers, elt, target,
verb, errors, withCredentials, timeout, path, triggeringEvent.

For an ordinary unboosted native GET form:

- boosted is an own property with value undefined; useUrlParams is true.
- formData/unfilteredFormData are actual FormData. Their parameters proxies
  are backed by the respective FormData and preserve repeated-value behavior.
  The proxies are distinct objects; observe values and identity separately.
- Headers object includes HX-Request='true', HX-Trigger=id-or-null,
  HX-Trigger-Name=name-or-null, HX-Target=target-id-or-null,
  HX-Current-URL=location.href. Plain GET has no Content-Type header.
- elt is the form, target is the actual selected element, verb is 'get',
  errors is [], withCredentials=false, timeout=0, path is raw action/hx path,
  triggeringEvent is the actual native submit event.

References: d.ts67–89; JS3505–3737,3750–3767,4243–4292,4522–4539.
After configRequest, request construction copies path, verb, headers,
parameters, errors, useUrlParams into locals (4541–4559). Later XHR setup reads
withCredentials and timeout directly from requestConfig; this is not an
exhaustive consumed-mutation list. Replacing formData alone is not
the consumed mutation path. Canceling configRequest stops before XHR open/send;
allocation of the real XHR happened earlier at4450 and does not mean a request.
Verb-dependent headers and initial input extraction happen before configRequest;
rereading a changed verb does not recompute them. Test the actual sent request,
or explicitly mutate related fields, without inventing a second derivation.
Full value filtering and validation remain separately scoped Arc03 work.

## Response information

Exact responseInfo keys are xhr, target, requestConfig, etc, boosted, select,
pathInfo. failed, successful and keepIndicators are optional and initially
absent. Native etc is {}, boosted is an own property with undefined value,
select defaults to null (4332–4333), and pathInfo has requestPath,
finalRequestPath, responsePath, anchor. Initially responsePath is null;
no-fragment anchor is an own property with undefined value. After response,
responsePath is pathname+search (4081–4090,4620–4624). hx-select resolves
separately inside swap at4978–4981; it is not responseInfo.select.

beforeRequest, beforeSend, beforeOnLoad and completion reuse the same
responseInfo and live XHR/target/requestConfig/pathInfo references
(4604–4618,4674–4695,4855–4862,4620–4629). beforeRequest cancellation stops
send. beforeSend defaultPrevented does not stop send. Progress-event detail
is a different shape; never infer it shares responseInfo.

## Before swap

beforeSwap is a shallow merge of all responseInfo into an ordinary object
with shouldSwap, serverResponse, isError, ignoreTitle, selectOverride,
swapOverride (d.ts131–138, JS4921–4930). It shares the reference-valued children.
Default200 has shouldSwap=true/isError=false and actual xhr.response string.
ignoreTitle/selectOverride/swapOverride are present with undefined values
on this ordinary default rule (264–268,4900–4909). Core adds no direct status
property; inspect xhr.status. detail.elt is the current event dispatch element:
triggering element for responseInfo events, selected target for beforeSwap.

Accepted beforeSwap later assigns failed/successful to responseInfo. Its merged
beforeSwap object does not acquire those later keys. Cancellation returns
before assignment, so afterRequest/afterOnLoad reuse responseInfo with the
flags absent (4932–4947,4620–4629).

## Safe observer projection

Project own-key presence, defined/null/value Booleans and selected primitive
values; JSON omission alone cannot distinguish absent from own undefined.
Project references only as identity Booleans, never stringify live event/XHR/
DOM/configuration graphs. configRequest detail is requestConfig;
beforeRequest/beforeSend/beforeOnLoad share responseInfo; beforeSwap is a new
shallow object with shared children. Observe the actual network request for
configuration effects. Write serialized receipt DOM before marking Complete.

boosted's declared boolean type and anchor's declared string type differ from
the ordinary runtime undefined values. Preserve actual observable semantics;
do not normalize them to false or null. The matched form/request matrix remains
bounded, with full validation/sync/configuration/extension work in Arc03.
