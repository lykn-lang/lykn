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
