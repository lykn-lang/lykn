# Root-owned native browser and repository receipts

CDC transcription of actual packets from `/root`, who owns the in-app browser
surface and isolated canonical gate. These are attributed observations, not
CDC/reviewer CUA execution or final Slice02 acceptance. The real Lykn fixture
and actual pinned upstream/staged product supplied behavior; no injected DOM,
synthetic activation, fake XHR or expected-outcome generator supplied it.
This interim record is updated by appending subsequent frozen attempts.

## Native POST smoke

Session 29447, fresh in-app tabs 47 ESM and 48 upstream, one actual Submit form
action each: POST /receive with count=1, URLencoded Content-Type and exact body
`tag=red&tag=blue&checked=yes&radio=left&colors=red&colors=blue&note=two%20words%20%26%20plus%2B&intent=save`.
Disabled/unchecked controls were excluded. Trigger=request-form, target=
swap-target and own page URL headers matched; selected mutation and six-event
target sequence matched. Root directly read counts and served runtime SHA
`0a14b4b746268d37814d71c6b1fa4f7294165b5076bbb4f18e96d5ada118c607`.
This is the first partial smoke, not final candidate evidence.

## Request/configuration batch at runtime 4418

The announced frozen server was session 77289/PID 26790 on port 8116, runtime
`4418f38726ce3a121e01787668888d7eded095a2485d8a62f83a4417677bee6a`,
observer `898b97f77c1af93c462738bd05d81723ee7470ca2419c35635259a38f09cec6b`.
Root reused tabs 49/50 with fresh documents and one native submit per case.

- Upstream/ESM POST, GET, DELETE and PUT wire cases passed. POST/PUT had the
  exact ordered nonempty URLencoded body. GET/DELETE preserved existing mode/
  case query then appended the same ordered repeated values/encoded characters,
  with zero entity bytes. GET Content-Type=null/bodyPresent=false. DELETE
  Content-Type=application/x-www-form-urlencoded and bodyPresent=true but body
  empty in both receivers. Do not normalize that field to false; source
  send(null) and receiver body-stream presence are distinct observations.
  HX fields, normalized responsePath, selected DOM and six-event200 sequence
  matched except each page's own mode/URL.
- config-mutate failed exact order: both POSTed the mutated path/header with
  parameterTagCount3 and the same value multiset. Upstream retained leading
  tag=red&tag=blue and appended tag=green&extra=from-config at the end; candidate
  removed old tag entries and grouped all three at the end. This is a retained
  exact-wire failure. Source repair uses upstream push's append-only special
  case, not generic delete/reappend.
- config-verb GET→POST retained URL parameters, empty entity and no Content-
  Type, matching source's earlier original-verb derivation. configRequest and
  beforeRequest cancellations each made zero business requests, with their
  cancellation Booleans true. beforeSendDefaultPrevented=true still made one
  matching POST.
- PATCH submitter override matched actual method, source=submitter path and
  body ending intent=normal. Native checkbox change made one GET with
  changed=yes and zero entity bytes. Reserved .invalid path mutation was
  rejected in both, request=null/local counter0 and unchanged DOM. Empty
  trace means the selected response-event subset, not no HTMX event at all.
- Classic POST failed delivery: Ready then native browser fallback navigation,
  no Complete, counter0. Root directly proved /pkg/htmx/classic.js HTTP500
  because the extra file in dist had been removed. This does not establish a
  classic runtime submit-handler defect. The artifact was moved to dedicated
  fixture output for the next attempt.

Root's direct asset/count reads after releasing this batch got connection
refusal because it had stopped. Do not claim successful independent post-run
hash reads for those attempts. Retain CC's announced frozen source-run identity
and the actual UI outcomes with their attribution.

## Corrected push and status batch at runtime 7936 / source ecb1

Server session 22797/PID 28570 announced actual HTTP 200 runtime and classic;
runtime `7936f64212dc9f682f3f67c46e9074f96d6085a3da12392f07c21f2194fa1b8a`.
The proposed source was frozen as
`ecb1f3de53d56e03994e585294ed71b906bdfa1d`.

Corrected config-mutate passed exact ordered raw body in both upstream/ESM.
Classic POST still failed delivery for a distinct reason: HTTP200 asset
`19c9c8c827369eec5d124beef8741107bd6d1e7bbc746350421a7106a9231a63`
had top-level ESM export at line733, causing Unexpected token export and
native fallback/count0. Root inspected served/local bytes. A genuine IIFE
rerun is still required; a filename or HTTP200 alone does not establish it.

Six actual native upstream/ESM status clicks each made one bodyless GET with
unchanged target/sibling and 150ms quiet window:

| Response | beforeSwap | Outcome flags at completion | Selected trace |
| --- | --- | --- | --- |
|204| shouldSwap=false, not canceled | successful=true, failed=false | beforeOnLoad,beforeSwap,afterRequest,afterOnLoad |
|404 accepted| shouldSwap=false, not canceled | successful=false, failed=true | beforeOnLoad,beforeSwap,responseError,afterRequest,afterOnLoad |
|404 canceled| shouldSwap=false, defaultPrevented=true | successful/failed absent | beforeOnLoad,beforeSwap,afterRequest,afterOnLoad |

No afterSwap/afterSettle occurred. Both modes agreed on selected targets;
responseError dispatched from run-response. This is selected-event coverage,
not full error/lifecycle API acceptance. Accepted200 shouldSwap=false and
genuine classic reruns remain pending after this released batch.

## Exact provisional repository gate

Root ran clean exact ecb1 in its disposable Git checkout. Standalone
make test-suite started without dist and passed 1662 tests/76 steps; canonical
make check passed Rust, the same 1662/76 and 482 docs. Both exit 0, final status
clean. Logs are `/private/tmp/lykn-p09-a02-gate.QkgeMa/` files
`s02-ecb1f3de-no-dist-test-suite.log` and `s02-ecb1f3de-make-check.log`.
Root will rerun the exact final revision after pending observer fixture change.

## Genuine classic and accepted200 no-swap at d5fede2a

The observer-only source commit was
`d5fede2a5b9d2a595db712ad6091170b268b9ea7`; product runtime remained 7936.
Root's final targeted session used true classic IIFE SHA
`167f01e567f42a317cdadcf4d7bdc56bac27354b8a2bf3a4ede522a38dd74e85`,
independently HTTP-preflighted as an IIFE with no top-level imports/exports.

Actual classic POST made one POST with the expected ordered URLencoded body
and selected mutation. Classic beforeRequest cancellation made zero requests
and left the target unchanged. Classic204/accepted404/canceled404 matched the
upstream/ESM selected traces and flags above. Fresh no-swap upstream tab52,
ESM tab53 and classic tab55 each made one GET with xhr.status200,
shouldSwap=false/defaultPrevented=false, unchanged target/sibling,
beforeOnLoad→beforeSwap→afterRequest→afterOnLoad, successful=true/failed=false
and no responseError/swap/settle. All were genuine native interactions.

Root's independent post-case reader confirmed counts plus the same classic,
runtime7936 and observer
`a59134ea996b5aa13127da34d95ec51de8c614b818ba056ebb8943f2e96590ab`.
The two earlier classic delivery failures remain historical failed attempts.

Fresh independent source review then found a distinct scalar proxy assignment
order defect at ecb1: native FormData.set preserves an existing key's first
position, whereas upstream's property setter deletes then appends. The prior
mutation case only assigned a new extra key and did not cover replacement.
CDC commissioned the narrow setter repair plus existing-note assignment in
the real mutation case; its new wire replay/commit/gates are pending. Root's
intermediate d5 gate was interrupted before dispatch, so no d5 gate pass is
claimed. Earlier ecb gates remain valid for that provisional source.

## Scalar assignment correction at1ccdaa8e

Root's exact source `1ccdaa8e96d08dadc6bd1b3c5aad76984096f987` passed normal
no-dist test-suite and canonical make check, exit0/clean. Native upstream/ESM/
genuine classic tabs56–58 each made one POST with exact body
`tag=red&tag=blue&checked=yes&radio=left&colors=red&colors=blue&intent=save&tag=green&extra=from-config&note=changed`.
Requested path/header, selected mutation and event fields matched. Direct
post-run HTTP confirmed three counters/headers/body and consumed runtime
`0146e6d8bdaf5a7779e1b0250d9ef85fc614de5aea199d1d4afc2061da41de98`,
classic `d0aefdf04ba5d37546b0e4f771ef2fb3d21bc8bc5502791d19800b12850ae72a`,
observer `d6f9bd4f591a29d2ee7b377652a4c6a5ca6f3e4934d2f76c1deef073422ab1cb`.
Logs are s02-1ccdaa8e-no-dist-test-suite.log and s02-1ccdaa8e-make-check.log
in the recorded root gate directory.

Independent review then identified fixed-arity splice and raw callable-array
behavior as another in-scope source defect. The first real five-case splice
batch proved ordered wire effects but did not observe return values; static
inspection still found the generic branch returning Reflect.apply's result
instead of upstream undefined. These are distinct from the passing scalar case.

## Generic methods and submitter collision at5fe51453

Source `5fe51453ab4f331346213474f062495091d86ed4` corrected generic method
return/synchronization and introduced native POST/GET same-name submitter
cases. Root exercised nine freshly zero native cases; every counter was1.
Splice returnedUndefined=true, with one tag after tail deletion or four ordered
tags after multi-insert. POST collision retained draft+save; GET retained only
save and sent no entity/Content-Type. Selected node count1 and six normal
events matched, and root directly confirmed the served frozen hashes.

The initial default-host-sandbox no-dist gate failed with15 native subprocess
permission errors (1647passed,76steps,exit2), retained as
s02-5fe51453-no-dist-test-suite-sandbox-denied.log. Root reran the same unmodified
recipes with normal native process access: no-dist1662/76/fail0 and canonical
Rust+1662/76+482docs, exit0/clean. Successful logs are
s02-5fe51453-no-dist-test-suite.log and s02-5fe51453-make-check.log.

The colliding ordinary control was last in that fixture, so these receipts did
not establish interleaving. Independent source review found non-GET still
deleting/reappending the existing same-name group. CDC commissioned append-only
non-GET handling, keeping GET delete+append, and moved the ordinary draft
control before differently named controls. This retains5fe evidence without
claiming it exercised that previously absent condition.

## Final interleaved collision at880cb728

Final source `880cb7289aacf26875c759b7d074eeb075345b3d` received five genuine
fresh native cases: upstream/ESM/classic POST and upstream/ESM GET. Each made
exactly one request, selected1 and the same six normal events. Every POST body
was exactly
`intent=draft&tag=red&tag=blue&checked=yes&radio=left&colors=red&colors=blue&note=two%20words%20%26%20plus%2B&intent=save`.
GET preserved the remaining ordered query ending intent=save, with no draft,
bodyPresent=false and no Content-Type. Root independently confirmed actual
served runtime/classic/observer hashes against this freeze; complete hashes
are in the producer and independent byte-reproduction records.

Root's exact880 detached checkout was clean. Standalone make test-suite began
without dist and passed1662/76/fail0; make check passed Rust/build/lint/citations,
the same1662/76 and482docs, All checks passed, exit0/clean. Logs are
`/private/tmp/lykn-p09-a02-gate.QkgeMa/s02-880cb728-no-dist-test-suite.log`
and `s02-880cb728-make-check.log` there. The narrow final diff is submitter-order
logic plus fixture placement; previous splice/return/status/normal-wire proof
is retained with that explicit source-diff boundary. Separate independent
final source/package assessment and CDC acceptance still govern S02 closure.
