---
project: project09-htmx-port
arc: arc02-core-request-and-swap
slice: slice02-request-construction
status: complete
version: "1.2"
planned-release: null
depends-on: [slice01-native-get-response]
---

# Request construction

Extend the accepted actual lib/htmx engine to ordinary native form requests,
basic verbs and URLencoded controls, mutable request events, and default
status/no-swap/error behavior. CDC accepted Slice01 at source
`2be042c59ba734c06871f02f0596a1f307762fb7` after independent review and real
gates, then issued this slice immediately. Existing whole-Arc02 Autonomous
authorization permits slice-to-slice continuation without another approval.

## Acceptance

CDC accepted exact source `880cb7289aacf26875c759b7d074eeb075345b3d` after
fresh independent final review, root's genuine native/HTTP comparisons and
clean exact no-dist/canonical gates. RQ-01–05 are done for this selected
ordinary request matrix. See [CDC verification](cdc-verification.md),
[close](closing-report.md) and [retrospective](cdc-retrospective.md).
S03 proceeds fully from this source; its earlier conditional admission is
historical. Full Arc02/project and downstream obligations remain open.

Use source worktree `.worktrees/project09-arc02-core`, branch
`codex/project09-arc02-core-request-swap`, retaining the Slice01 commits and
compiler pin `7c61da5c94f96a2a4323e43602ffdaa422357e1f`. CC owns the source
index/outputs and artifacts/reproduction.md plus proposed closing report.
Independent Luna reviewer owns artifacts/reviewer-report.md. CDC owns planning
status/index; root owns in-app interaction and isolated exact-commit full gate.
Protect concurrent Arc08 and unrelated changes. No integration/publication.

## Frozen source contract and boundaries

The immutable upstream remains htmx2.0.11
`fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`. The independent source packet is
[ordinary request preparation](../artifacts/request-construction-source-contract.md).
Freeze observer members and identities from the independent
[event projection checklist](../artifacts/request-event-projection-contract.md).
The [independent readiness note](artifacts/reviewer-preparation.md) records
the original-verb derivation caveat and later swap-contract preparation.
Recover consequential complete function boundaries if needed. Product source,
not the observer or responder, performs extraction/encoding/events/requests.

Implement native form submit and default input change, ordinary successful
controls via real browser FormData, duplicate values, checkbox/radio/multiple
select and disabled omission. Native clicked submitter name/value and supported
formaction/formmethod overrides must retain upstream priority. Use real XHR.
Default GET/DELETE encode values into URL with existing query; POST/PUT/PATCH
use URLencoded bodies. Preserve repeated pairs, source encoding and null URL-
mode body. Set source-backed HX headers and non-GET URLencoded Content-Type.
Do not silently use URLSearchParams plus-sign spelling where upstream uses
encodeURIComponent percent spelling.

configRequest exposes ordinary live configuration and rereads implemented
path/verb/headers/parameters/errors/useUrlParams. Preserve actual FormData and
public repeated-value semantics. beforeRequest/beforeSend and later response
events carry the source-backed shared responseInfo/live XHR. Pre-send
configRequest/beforeRequest cancellation produces no server request;
beforeSend preventDefault does not cancel send. Do not invent progress-event
detail identity. Distinguish request cancellation from post-response beforeSwap.

Preserve default status handling: 204 no-swap/nonerror, other 2xx/3xx swap,
4xx/5xx no-swap/error. Selected actual 200/204/404 routes establish the observed
denominator, not every network status. beforeSwap still runs for no-swap;
accepted callbacks can suppress swap or mutate supported fields. Canceling
beforeSwap returns before outcome flags and later responseError. Completion
events still occur on normal real XHR load. Keep owner-local boolean/control
flow unless an actual local ADT benefit is demonstrated.

Arc03 retains extended trigger grammar, include/params/vals/vars inheritance,
full validation, multipart/files, synchronization/abort races, redirects/history,
OOB/partials and full API/configuration/error/extension-host parity. Arc04 owns
SSE; no stub/export. Arc05 owns useful staged typing and whole delivery/release.
Ordinary swap strategies beyond current innerHTML grow in Slice03. No consl
dependency until its actual source and applicable composition contract exist.

## Real observation matrix

Freeze exact authored markup and controlled HTTP response before UI. Suggested
minimum cases may combine independent fields while retaining explicit counts:

1. Native POST form with ordinary text/repeated values, checked/unchecked
   controls, disabled/fieldset omissions and multiselect; exact received body.
2. Named submitter overrides to PATCH path/method, observing its priority value.
3. GET form preserving an existing query and repeated pairs; PUT URLencoded
   body; DELETE default query. Each has its own one-request receipt.
4. Native input change uses the default change activation, not a synthetic
   event. A real user edit/blur or other native change action drives the path.
5. Mutable configRequest path/header/parameter and representative verb or
   useUrlParams mutation, verified by actual HTTP receipt and live references.
6. Fresh configRequest and beforeRequest cancellations with zero server hits;
   beforeSend preventDefault still makes one request.
7. Real204, real404, canceled-beforeSwap404 and accepted shouldSwap=false200;
   observe DOM, error/completion events, flags and cancellation distinctions.

Use the same Lykn-authored observer/markup against pinned upstream and staged
candidate ESM. Replay representative newly changed form/event/error routes in
actual classic IIFE as well; record that denominator and shared runtime byte
relationship rather than claiming unrun cross-products. Root owns actual CUA;
no browser DOM injection, synthetic activation or fake XHR. The real receiver
records method/URL/headers/body and returns the declared status. Separate
mode/case counters and clean restarts keep attempts distinct. Preserve failures.

## Source scope and gates

Allowlist: existing `lib/htmx/{runtime.lykn,mod.lykn,browser.lykn,README.md}`;
cohesive additional request module(s) under lib/htmx only if warranted;
`test/htmx/` and `test/fixtures/htmx-browser/` Lykn/config fixtures;
`project.json` only for genuine contributor aliases; `deno.lock` only generated
local member metadata. Do not change compiler/Rust, generated bytes, license
metadata, unrelated root documentation or other arcs. Additional paths require
CDC-scoped recording before writes. Helpers/validators/JSON logic remain Lykn.

Compile/lint focused source early; keep fixtures outside product build tree.
Run actual lykn build/dist and fresh copied-stage consumer via generated export
map, cold API import and affected retained graphs; inspect stage contents and
declaration limitations. Run normal stock make test-suite without depending on
dist leftovers. Freeze an explicit-path source commit with both trailers, then
root runs canonical make check at that exact commit and reviewer independently
reproduces source/package/affected behavior gates using separate outputs.
No safety/staleness/citation bypass, auto-accepted snapshots, or seeded outputs.

Close all RQ rows with actual attribution, CC report, independent row walk,
CDC assessment/retrospective and arc/project bubble-up. Then immediately open
Slice03 under existing authority. If a real hard block appears, preserve the
minimal source/command/pin/failure and owner, continue independent in-scope work,
and report the exact unresolved dependency instead of a speculative ticket.
