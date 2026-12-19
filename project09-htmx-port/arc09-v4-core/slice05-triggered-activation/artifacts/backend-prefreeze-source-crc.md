# S05 immutable backend source-only readiness CRC

Reviewed the two immutable copies at `/private/tmp/lykn-p09-s05-backend-review.X8rLZ292`:

- `trigger-server.lykn`: 555 lines, SHA-256 `e93ba65b220b7b35a7913d89ddb985ed2e3602411b30e1680e781b4a92d70fba`.
- `trigger-protocol.lykn`: 352 lines, SHA-256 `e8341b02a759e15e371c485b50619b58ed3dd80f6017443ed9338fcaf0bc1b8e`.

Read both complete files against the current Slice05 spine, ordinary protocol
contract, iteration03/04/05 and the canonical 2026-12-19 protocol
proportionality decision. This is a source-only readiness read: no compile,
protocol execution, server, browser, host/WIP input, or source/planning edit.

## Confirmed material gap

`handle-advance` does not bind the terminal effect to the actual request
signal's recorded abort state. The server creates and exposes
`signalAbortedSlots` in the case state/view (server lines 38–46, 265–270), and
the real request-signal listener records the slot when abort fires (lines
376–377). However, its advance predicate (lines 294–302) authorizes
`retire-A` solely from `slot=A`, `stage=retire-A`, `ordinal=2`, a slot already
seen, and nonterminal state. It never checks `signalAbortedSlots`. The release
branch (lines 311–321) then consumes the waiter and returns 204 for `retire-A`.

Consequently a validly correlated `retire-A`/ordinal-2 advance can retire a
still-live pending request before its `AbortSignal` fires. Conversely the
ordinary `release-A` stage is accepted for any currently held A ordinal; it is
not rejected for the expected aborted A2 occurrence. Both paths permit the
server's held-response transition to diverge from the actual client abort
outcome. The current protocol exercises only abort-then-`retire-A` (protocol
lines 264–285); it does not try retire-before-abort or release-on-A2 negatives.

Minimum source correction for a later authorized fix: require the recorded
signal-aborted slot for `retire-A`, and reject `release-A` for the A2
retirement occurrence (or otherwise bind the stage to the exact expected
occurrence and its live signal state). Add real protocol negatives that try
both invalid transitions while the same actual waiter is held and assert
rejection plus unchanged held ordinal/active timer; then preserve the existing
real abort→retire positive. This uses the actual server-created waiter and
real `AbortController`, with no synthetic service or lifecycle event.

## Other inspected contracts

The route construction and main app validator are coherent on this read:
page registration requires exact mode/run/nonce/case and rejects replacement;
current URL requires the exact loopback origin, pathname and four query keys;
app requests require exact query order/literals, route/case/source/method,
body/content type, `HX-*` fields and matching registered state. App attempts
are recorded before validation and accepted arrivals only after validation.
The protocol distinguishes scoped attempts from global attempts, proves
rendered-page correlation, idempotent registration, wrong method/current URL/
run rejection, G4 evidence negatives, stale release replay/ordinal negatives,
wrong failure nonce, failure retirement, post-failure app rejection, and
unknown nonstatic routing.

The failure waiter path clears its timer and held record through the same
waiter closure before returning 503; failure remains terminal and later app
requests are rejected. The 300-second held deadline invokes the waiter and
returns a 503 rather than leaving an unbounded live response. The proportional
view/receipt split and actual bounded-body reader imports are retained.

## Disposition and limits

This is a confirmed source-contract defect in the immutable backend copies,
not a compile/runtime result. Do not use these bytes for whole-candidate
readiness until the return is resolved and the final real backend protocol
re-exercises the corrected stage guards. No conclusion is made about the
separate mutable host build. The rest of the route/accounting review above is
static only. No RF is closed and no review-return count is claimed by this
readiness note.

## Narrow correction: do not require server-signal propagation

The confirmed defect is the stage/occurrence mismatch: the advance predicate
accepts `release-A` for any active A ordinal, including ordinal 2, even though
the issued L3 sequence assigns A2 to `retire-A` (iteration03's “A0→B1→A2,
with A2 actually retired at ordinal2/status204”; the protocol positives use
release-A/A0, release-B/B1 and retire-A/A2). The actual protocol must add a
negative `release-A`/A2 attempt while that A2 waiter is held, and verify the
server rejects it without consuming the waiter or timer. This is a direct
stage/ordinal guard derived from the issued sequence.

I withdraw the stronger assertion that `retire-A` must be rejected until
`signalAbortedSlots` records Deno's request signal. The issued native contract
requires the real browser request's `AbortError`/signal/no-response evidence
and then the exact ordinal-2 retirement; it does not state a Deno transport
signal-propagation prerequisite. The current `signalAbortedSlots` diagnostic
also records only slot names, not occurrence ordinals, so it cannot by itself
prove A2 was the request that propagated abort. Require that server-side
prerequisite only if a separately issued source contract makes it explicit.
The browser's actual abort outcome remains mandatory, and this correction does
not weaken that native oracle.

## Corrected immutable snapshot review — source/emission only

The later immutable snapshot at `/private/tmp/lykn-p09-s05-backend06.56CEGaJf`
addresses the confirmed stage/occurrence gap. `trigger-server.lykn` is now
SHA-256 `95540e66620695e193aea5fa30e7bdeb7d552c827d37c8359a0375896578aaa4`;
the paired `trigger-server.js` is
`9fa5538e5bf4be182568577b6a36fa0325bfebff2a02acb7cf5039cd27bda76a`.
`handle-advance` first confirms the actual waiter/current ordinal (409 on a
missing or stale hold), then checks the exact allowed tuple before deleting
the waiter or held ordinal: A/release-A/0, B/release-B/1, A/retire-A/2. The
same check is present in emitted JS immediately before waiter deletion.
Therefore a live held A2 cannot be released as 200, while the required A0/B1
releases and A2 retirement remain reachable. The earlier Deno signal
propagation concern remains withdrawn; the browser abort oracle supplies that
evidence.

The paired `trigger-protocol.lykn` is SHA-256
`248063d96052aa55f099fabddd6a1405be2752e68648b4848663bdc27f3f5b17`; its
emitted JS is
`b9f1f12a916897811655b8d4c174a5733122eb1511e08cfd97d407eb6873f430`. It now
holds A2, submits the wrong release-A/A2 tuple, reads before/after views and
requires 400 plus unchanged phase, held ordinal, timer count, created/retired
slots and app/global counters; it then runs the actual abort→retire-A/A2
positive and requires the browser fetch rejection to be AbortError and the
server retirement record/status 204. Static reachability and source/emission
alignment are clear. The independent fresh protocol execution with matching
pre/post source hashes is still pending; the earlier PASS output is not
attributed to these exact snapshots until that run is retained.

## Fresh protocol iteration 11 — bounded execution reconciliation

The retained output now corresponds to the corrected backend06 source/emission
hashes above. `/private/tmp/lykn-p09-s05-cc/protocol-iter11.stdout` is SHA-256
`4c5a2005818bcfa014f995d8bd650c38f865ce0957ba5d515d1631b79791bf8f` and
contains `protocol-pass`: 10 actual app attempts, 5 accepted arrivals, 36
control attempts, 4 registered runs, and the wrong A2 release tuple at 400.
The queue result records the wrong-A2-stage 400, ordinary A0/B1 release 200s,
then actual Fetch `AbortError` and A2 retirement ordinal 2/status 204. The
failure case records wrong nonce 400, actual held response 503, timer count 0,
and later app 422. G4's early and four negative evidence requests are all 400;
the correlated E6 wrong requests are 422 and its positive app request is 200.
Protocol stderr is empty (SHA-256
`e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`). Parent
reports actual command exit 0.

Server startup stdout is empty. `/private/tmp/lykn-p09-s05-cc/server-iter12.stderr`
is SHA-256 `8b8601edcc3cbfea21749e2f3c623094c1a45862813c26aabc4011dfd64d9b7a`
and records both listening on `127.0.0.1:8152` and Deno's legacy
`Request.signal` warning. Preserve that warning; do not call server stderr
quiet. Parent reports the owned server stopped with exit 130. The warning
reinforces why this review does not require server-side request-signal
propagation as a precondition for the browser's separately observed abort
oracle.

The parent supplied identical before/after hashes for the two Lykn sources,
their two normal outputs, `trigger-index.html` and `controls-reader.js`, with
the exact four source/output identities already listed. The raw protocol run
is therefore linked to the corrected pair by the supplied hash checkpoint.
The complete expanded actual argv/cwd/env packet was not included in this
reviewer's retained message; preserve CDC's separate literal argv record
rather than reconstructing it from the summary. The command shape supplied
was pinned Deno `run` with network restricted to loopback port 8152 and read
access limited to the host target, fixture, pinned upstream dist, staged
candidate and classic bundle for the server; the protocol process had loopback
network plus host-target read only. This is bounded backend proof, not a
review of the still mutable host, whole ordinary freeze, native matrix, or RF
closure.

## Literal argv provenance and bounded gate disposition

The full quoted actual argv and cwd are now preserved in
`/private/tmp/lykn-p09-s05-backend06.56CEGaJf/execution-record.md`, SHA-256
`34c337869a690bfc72e250c559d5ac121a3266a8f0cfb539bf6abdeb5d76a6fb`. That
record attributes command exits, before/after hashes, and runtime ownership to
CC's tool reports; my evidence is the direct source/emission inspection and
the retained raw output hashes above. No inherited environment snapshot was
provided, so none is claimed. It also preserves iter10's stale-hash handoff as
provenance rather than treating it as exact-input proof.

Bounded disposition: the corrected backend source and emitted output are
statically aligned, and the fresh protocol's retained stdout is consistent
with the assertions and corrected hashes. The run was reported as exit 0 with
10 app attempts, 5 accepted arrivals, 36 controls and the A2 wrong-stage 400
plus real abort/204 path. Protocol stderr is empty; server stderr contains the
actual legacy request.signal warning. The complete argv/cwd and limits are
now directly reviewable in the execution record. This is backend-only
readiness: no independent re-execution, complete raw HTTP response archive,
mutable-host review, browser/native acceptance, final makecheck, RF closure,
or additional source-return accounting is claimed.
