# Slice05 viewport operator witness design

Geometry, stage order and stimulus limits are proposed inputs. Action IDs, URLs,
counter totals and waits become literal in the reviewed fixture/run packet.
This design uses the 4.0.2 source at b3ad39a947fe6ee48dd5e9958959e24964dac430.
Its on-trigger branch at src/htmx.js:823–840 sets the native observer options,
observes the resolved from targets, dispatches one public non-bubbling
`intersect` on the first intersecting entry and disconnects for revealed.
Ordinary cleanup at 1007–1024 also disconnects each retained observer.

Past Arc03 Slice11 receipts establish a workable in-app native technique.
Their 0.5 threshold run observed `0/false → 1/true → .25/false → 1/true`.
Use that technique to obtain a fresh v4 witness. A positive overlap ratio alone
does not specify the native Boolean, and a missing callback is a separate result.

## Shared method

- Render explicit scroll roots with fixed dimensions, integer CSS offsets and
  no animated scrolling. Each root and its visibility are independently
  confirmed. Put only the tested target in each passive observer, except for
  the specific multi-target case. Change scroll position via fixture controls
  initiated in the in-app browser. No dispatched intersect events, fake
  instances, constructor patch, callback replacement or manufactured entries.
- Run one independent passive native IntersectionObserver per option set with
  its matching real root, target, threshold and margin. Preserve every native
  callback batch and every entry in order. Record target ID, intersectionRatio,
  isIntersecting, entry.time, boundingClientRect, intersectionRect and rootBounds,
  plus actual root/target layout and scrollTop from that stage. Observer objects
  are independent. Their batches describe their own delivery and are paired
  with the product's separately observed events, never labeled product batches.
- Direct listeners on the real observed nodes log the dispatched product
  `intersect`, including target/currentTarget, bubbles, cancelable and composed.
  For delegated request triggers, separately record request source/router
  element, outer handler identity, lifecycle and actual HTTP receiver.
  The event is a product-dispatched CustomEvent even though native observer
  delivery is the initiating cause. Listen directly since bubbles is false.
- Advance after actual layout and named observer/application completion guards.
  For quiet stages, keep a bounded window after the positive layout or observer
  guard, record full callback count before/after and measure event/request
  silence against exact receiver and global nonstatic-attempt deltas. An
  expected absence needs a positive geometry or observation guard. Persist
  full arrays and ordered identities even when live receipt size is limited.
- Upstream ESM and plain classic first, followed by candidate ESM and actual
  plain IIFE classic after frozen byte/guard checks. Preserve each raw record,
  terminal status and relevant console rows. Stop a mode on the first
  unexpected result without restimulating.

## Proposed profiles

**Threshold crossing.** With a 200 px nested root and 100 px target, drive
physically clipped, fully visible, 25% visible with the target still crossing
one edge, then fully visible again. Run an explicit 0.5 and separate default
or zero control on identical geometry. Initially no product event/request.
At full visibility each has exactly one fully reconciled request. At quarter
visibility require the actual passive callback when one occurs and capture all
flags. If native delivery is below threshold with false, require no product
event/request. If a browser really supplies true, record that as a newly
observed platform distinction and stop before calibrating candidate thresholds.
For the zero control, compare the full arrays even when no entry is delivered.
Require the second 0.5 product event/request on return to full when the browser
crossing is reproduced, and compare the zero control against unchanged native
delivery and counters. Distinguish clipping, quarter geometry and each callback
stage in receipts.

**Signed root margins.** Provide three equal, unrelated nested roots of
200 px height with a 40 px target, using zero, positive bottom margin
`0px 0px 60px 0px` and negative bottom margin
`0px 0px -40px 0px`, all with real explicit root. Derive stage geometry from
actual rects. All start physically below even the enlarged root. At near-outside
relative y=220, positive is inside its enlarged root and zero/negative are
outside. At y=175, zero intersects the real root and negative remains outside.
At y=100, negative also intersects. For each first exposure require actual
passive entry, one direct product event and one reconciled application request
with expected identity. Already-intersecting zero-threshold lanes stay at
their previous count through each positive-to-positive move, subject to exact
upstream calibration. Check the later positive negative-margin exposure so its
earlier silence cannot be explained by a broken lane. Use separated pages or
layout with all roots wholly visible if the in-app viewport cannot fit them.

**Delegated observed element and single delivery.** Put the request owner
out of the observer's measured root and use `from` to resolve a stable distinct
target inside it. Moving the owner's geometry alone leaves the actual observed
target outside and remains quiet. Moving the resolved target inside gives a
direct `intersect` with target/currentTarget on that element, with lifecycle
and receiver attributed to the owner. A separate multi-target variant can
move two observed peers into view in one synchronous geometry stage. Verify
the first-intersecting-entry limit only if the independent passive observer
captures the expected co-delivery in one actual batch and the product direct
record gives one event/request. Record the chosen target and actual order.
If delivery separates into batches, exact single-batch applicability is
unproved. Preserve both batches rather than calling a two-batch run a pass.

**Revealed and cleanup.** Pair equivalent real revealed and repeat-intersect
lanes, each with direct passive witness and actual request/optional hx-on DOM
effects. Drive hidden → visible → hidden → visible. The passive observers
continue recording both positive stages. Revealed gives one total direct
event/request without `once`, while repeat-intersect gives two. This separates
observer disconnection from listener removal. A clean discriminator is separate
`intersect once` on a new lane: direct product events continue with native
re-entry while the application fires only once. For ordinary cleanup, use a
real htmx swap that removes a delegated request owner while its observed
target stays connected. Establish a successful request first, record actual
cleanup lifecycle and then run a fresh full exit/entry on the stable target.
The passive observer remains live, while no direct product intersect and no
application request from that owner follow cleanup. Count the cleanup swap
control separately from viewport applications and confirm no unrelated owner
uses the same native event/target.
