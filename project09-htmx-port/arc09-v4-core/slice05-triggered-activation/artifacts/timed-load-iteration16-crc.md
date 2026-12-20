# S05 iteration16 independent CRC

Status: source/emission review only. No browser, HTTP, server, product, or
test action was performed by this reviewer. Native release remains with root.

## Frozen input binding

- Assigned source: `3c1bd9c1d904c55d940bf955ea144652cb0ca9f4`, parent
  `29588dc997c2eb29ca05ddcd6209f3852ad8ae8f`, tree
  `83f9a25487ce310e93786177b9ed7dedb720539f`, clean.
- `trigger-timed-host.lykn` SHA-256
  `5f43a41b6a28eeac1045ce9057a0adaad4b20f72d1e8489bf276f650ddf916c1`.
- Normal emitted `trigger-timed-host.js` SHA-256
  `1724fb0c4d09e8e2cd8f6980838391e22b4951f42667b1ff2cbd3891144e439f`.
- `trigger-timed-prelude.lykn` SHA-256
  `6670671997bea80207051158fa442b93474a81c207701522e7f3bb459d857e17`.
- Final committed `trigger-timed-index.html` SHA-256
  `e9a79d595da2de789989ed04660386be1d804a6d7d53f323e0f5eda7a8d8d566`.
- Author's 14-row source/emission ledger SHA-256
  `cc5ce097f51bc2a80749c9d628f065070c153dd08c8a6598de55767caf7f9ab7`.

The preserved earlier backend protocol used HTML
`ac73213b370e0b7ef8edf27fe0d41d385c67e5e4a3b6ca8e82acff769a5dee0c`.
That is not the final HTML hash: final `e9a79d...` adds a statement diagnostic
to `tt-cleanup-statement`. The backend evidence must be qualified to its exact
prior six-input graph until the separately reported validation on final HTML
is retained. The earlier protocol's initial failed attempt had no retained
ledger capture; HTTP000 probes do not establish its original server status.

## Fourteen source rows reviewed

I read the full host, prelude and index sources, normal emitted host, and the
author's 14-row map. I traced each case helper and its finalizer entry:

1. `delay-reset`: A/B/C reset timing, changed D/unchanged D/E, three apps and
   two delayed statements are represented. Exact context-event identity is
   checked only for C, not all D/E contexts.
2. `throttle-tail`: leading A/trailing C and no B are represented, with exact
   A/C context identity checks.
3. `throttle-submit`: A/S requests and submit identity are represented.
4. `cross-default`: confirmed missing settlement wait before first quiet
   baseline; see blocker below.
5. `cross-replace`: same first-app quiet-baseline defect as default.
6. `cross-filter`: 300 ms pre-due zero then A positive is represented; exact
   A context event identity is not tied to the expected stimulus label.
7. `hx-on-independent`: same-form keyup statement and one delayed A app are
   represented; exact A request-context event identity is not checked.
8. `every-preserves-delay`: actual every event closes gate and delayed input
   later fires. Generic union capture does not bind the input context to its
   expected exact stimulus object.
9. `poll-adjacent-direct`: active gate-off tick calibration and poll1/poll2/
   restarted counters are represented. Retirement quietness is not measured
   in raw every events, and the node is reinserted while the gate remains
   closed, so the stated open-gate same-node no-process discriminator is
   absent.
10. `poll-spaced-force`: active tick calibration, removal/force, click and
    restarted app counters are represented. Its post-removal quiet check
    observes only requests, not raw every events.
11. `poll-swap`: held ordinal0, real region replacement and replacement click
    are represented. Post-swap old-poller retirement quietness observes only
    requests, not raw every events.
12. `startup-load`: initial and delayed load requests plus no-refire process
    are represented, but finalization rejects the two initial load contexts
    because their undispatched product-created load events are absent from the
    accepted event-capture lanes; see blocker below.
13. `pending-force`: old pending request absence and new P positive are
    represented; exact P request-context event identity and cleanup raw/
    marker transition are not asserted.
14. `pending-cleanup`: held request, release, cleanup timing, replacement and
    final app counts are represented. It records only the first after-cleanup
    timestamp, not exact three-node before/after order/count or raw/marker
    state; see evidence gap below.

## Confirmed findings

### False rejection: cross rows inspect before their first response settles

`run-cross` at source lines 244–257 dispatches submit S and immediately calls
`quiet-view(state, 2200, 1, 1)`. `quiet-view` first reads a paired view and
requires the expected attempt/arrival vector before beginning its quiet
interval (source lines 65–82). There is no `app-settled(state, 1)` between the
submit and this baseline. Ordinary response arrival latency therefore makes
the default and replace rows fail despite valid behavior. Await the first
actual arrival and after-request settlement before taking the 1/1 quiet
baseline.

### False rejection: startup load contexts cannot satisfy generic event capture

Prelude `capture-context` stores each original context/sourceEvent in the
ctx-keyed `sourceEvents` map (lines 24–45). Host `actual-event-captured?`
(lines 586–600) scans only `stimuli`, `diagnostics`, and `everyEvents`; the
finish loop applies it to every saved context (lines 652–657). The two initial
load source events are created by the product without dispatch and are not
present in those three maps. The separate load guest event is not either
request's sourceEvent. Finalization therefore fails startup-load even when
the two actual contexts and phases are otherwise correct.

Use a narrowly scoped startup-load check for exactly the two ctx-keyed
originals: actual source IDs `tt-load-immediate` and `tt-load-delayed`, source
event type `load`, and observed `target`/`currentTarget` null at config time.
Keep the dispatched stimulus/every lanes independent, retain later lifecycle
same-event identity, and keep the third load-guest diagnostic separate. No
synthetic load stimulus is appropriate.

### Evidence gap: polling quiet views do not observe source events

`quiet-view` compares app/arrival counters and global request totals, not
`everyEvents`. Adjacent polling removes `data-go`, detaches/reinserts the same
node, then checks two 750 ms request-only quiet intervals; it never reopens
the gate before the same-node no-process interval. Spaced polling removes the
trigger and force-processes, then similarly checks request-only quietness.
Poll-swap checks request-only quietness after the real region replacement.
Leaked interval callbacks could be filtered or otherwise produce no app
request and pass these checks. For each retirement discriminator, compare the
old source's raw every count before/after a settled quiet interval of at least
750 ms (and a three-period opportunity); for adjacent, reopen the gate on the
same node before the no-process observation. For swap, bind the comparison to
the original poller and complete the actual response/swap/finally settlement
before the baseline. This proves bounded observable silence, not timer-handle
destruction; pinned callbacks may self-retire after disconnection.

### Evidence gap: cleanup witness is weaker than the nested cleanup contract

Prelude `powered` at lines 126–130 means truthiness of `event.target._htmx`,
not the `data-htmx-powered` attribute. Pinned source `src/htmx.js:1007–1024`
removes `data-htmx-powered` before `after:cleanup` and only deletes `_htmx`
after that event when cleanup is forced. The current pending-cleanup helper
only waits for the first `after-cleanup` record and checks it occurs within
one second. It does not require one before/after event for each of parent,
form and statement, their order, or paired raw `_htmx` and marker states.
Case-scoped host listeners can retain exact event target and raw object
identity, and sample `hasAttribute('data-htmx-powered')` at before/after:
ordinary cleanup should preserve the raw object through the after event while
the powered attribute is absent. For `pending-force`, upstream
`process(owner,true)` synchronously cleans and then reinitializes the connected
tree; `_htmx` should be absent only between cleanup and init, then be a new
object and the powered attribute should be restored on return. Observe the
cleanup/init sequence and compare the new object with the retained old object;
do not require absence after the call returns. No prelude or product edit is
needed to add the host-only witness.

### Evidence gap: row-local source-event identity is not consistently bound

The generic `actual-event-captured?` proves only that a context's event equals
some captured stimulus/diagnostic/every event. It does not identify the
expected event for that row/context. Exact `context-uses-event?` checks cover
selected C/A/S contexts, but not cross R, cross-filter A, independent-keyup
request A, every/input, replacement clicks, pending-force P, or cleanup
requests. Lifecycle `sameEvent` preserves the context's initially captured
event, not that it is the row's expected object. Bind each expected request
context to its named actual event reference. Keep startup load on its separate
strict product-created-event rule above.

## Gate/evidence boundaries

Static source/emission review does not establish browser behavior. No native
timed row is accepted here. The sole browser operator must retain actual
upstream-first results, exact root asset/copy guard, per-row views and raw
captures, strict prefix checks, and final build/package gates. No source or
fixture changes were made by this CRC.

The separately retained backend retry against committed final HTML is
`/private/tmp/lykn-p09-s05-timed-cc16/backend-final-html/author-return.md`,
SHA-256 `f5ea04af049c66d01a1b1a03acc62159977251c94990e13694ff469e16a4aea7`.
Its six-input pre/post manifest matched, client exit was 0, and the nine
negative application requests were 422. Its final health read was 42/30/49;
the reviewer does not treat 48 controls from the preceding concurrent capture
as an earlier observation. The final-HTML retry repairs the input-applicability
qualification for the backend proof, but does not close the host/native
findings above.
