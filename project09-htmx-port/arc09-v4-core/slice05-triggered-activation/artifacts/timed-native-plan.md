# Slice05 timed activation operator witness design

Design only. Freeze actual case IDs, routes, stages, limits and oracle before
release. Use the real browser clock, product trigger engine, and app receiver.
A fixture control may dispatch real DOM Events or schedule real stimulus
timers, explicitly identifying scripted input. Ordinary browser-native
click/input evidence remains in the ordinary packet. Never schedule the
expected product result in the fixture.

Pinned b3ad39a947fe6ee48dd5e9958959e24964dac430 source735–865 and1007–1024
provide the timer and lifecycle oracle. Source tests for delay, throttle,
cross-spec timing and every are unit/__initializeTriggers.js68–100,188–235.
attributes/hx-trigger.js76–166 and312–335 covers the actual declaration
encodings, removal, force, outer swap, submit coupling and load.
attributes/hx-on.js246–271,380–397,536–574,605–613 covers statement timing
and load/poll effects. Individual assigned source occurrences stay accounted
for. Tests against mocked upstream transport inform expectations only.

## Measurement and sequencing

Measure actual stimulus dispatch, before/after process, config/request,
harness lifecycle notes, and event identity in the browser with a common
monotonic clock. Record actual server attempts/arrivals/response phase,
request identity, and all expected ACKs. Classify positive elapsed intervals
in the clock that observed both endpoints. A wall clock or server clock is
never subtracted from the browser clock. Preserve slow or unexpected runs.
Use event/request-order boundaries and elapsed lower bounds; avoid exact
timer deadlines and tight unrelated upper bounds. Choose sufficient readable
intervals and record the actual dispatch/guard order. An excess time due to
browser scheduling invalidates an affected stimulus precondition separately
from runtime mismatch. No operator clock pacing for millisecond separation.

Identify each real stimulus with an event object/identity or literal marker,
and require the same `ctx.sourceEvent` in the configuration receipt. For a
real wire discriminator, set the marker through the existing config context
of a deliberately declared test form. Server checks literal method/path,
body and marker, not inferred DOM text. Non-delivery needs bounded observed
quiet and exact global application-attempt deltas. Name the trigger event
type, immediate vs deferred currentTarget, and actual wire/arrival even where
alternate source tests checked only callback counters.

## Proposed timing cases

1. **Delay reset and statement parity.** Fire A, B and C within a delay using
   one short scripted stimulus sequence initiated by the in-app control.
   Ensure at least one measured discriminator after A's old due point and
   before C's due point, when actual scheduling supports it. No request
   before the final quiet delay. One trailing request with event C and one
   separately configured hx-on delta, then a quiet window beyond another
   full delay. Include changed+delay statement behavior after the first
   successful group, unchanged-value no delta and changed-value positive.
2. **Throttle leading and last trailing.** Issue three distinct inputs
   in one early window. A runs leading, with B/C after A while throttled.
   Only C issues on the first trailing edge. No B application attempt and
   no third request after a full final interval. A distinct eligible submit
   variant follows A and pending B before the window expires. Expected
   request order becomes A then submit, with B absent. Holding A at the real
   receiver when needed proves any submit admission effect separately from
   clearing the trailing event. Preserve fresh htmx configuration/event
   identities and exact app order, with no prescribed millisecond byte
   equivalence across formats.
3. **Cross-spec delay.** Pair accepted submit cancelling pending input in
   default and explicit `hx-sync="this:replace"` lanes, plus false-filtered
   submit allowing the original input through. Process each lane with both
   actual input and submit evidence. In cancel lanes require no input app,
   exactly one submit and its un-aborted actual signal. A subsequent real
   input proves the lost timer was superseded rather than disabled. A
   separate hx-on keyup statement does not cancel the request group's input
   delay and its own DOM effect is observed. For every+delay, gate/cap the
   positive polling count with the fixture's declared filter and retain a
   real every tick occurring before the original delay. Both request kinds
   must be witnessed with their distinct event identities. Use immediate
   responses and join the settled requests, or count configuration before
   admission, so request queue effects cannot impersonate timing outcomes.
4. **Poll and teardown.** Use separately named actual spaced and adjacent
   filter declarations. Before enabling, observe real every ticks on the
   element but zero configuration and wire attempts. Enable for a bounded
   exact accepted count (fixture sets its dataset gate synchronously in
   the final allowed configuration callback). Record raw native timer-driven
   events and exact real arrivals. Then exercise three separate endings:
   remove directly, remove the trigger plus force process, and actual
   outerHTML server response replacing the poller. The outer swap lane
   should have one real request and replacement/cleanup witness. For direct
   removal, retain the original element reference, wait multiple intervals
   for the detached-interval check, then reinsert the same element without
   processing and check that the existing plain tick listener remains
   quiet. Follow with explicit force processing as a separate positive
   control if needed. This distinguishes actual retirement from a detached
   node that temporarily cannot issue. For force, require literal native
   cleanup/init ordering plus old timer quiet and a working replacement
   event. Count any selector or timing controls separately. No unbounded
   polling during human wait.
5. **Load and timer-owner cleanup.** Register the lifecycle observers
   before the core initializes. For a startup load expect intentional
   navigation traffic with actual ordering, event object, logical source
   and no native listener for the load spec. Include an hx-on load immediate
   effect/this/event observation and one delayed load showing the exact
   quiet-to-issued transition. An ordinary reprocess must have neither
   duplicate immediate nor delayed activity. The teardown control arms a
   pending timer, then removes/force-processes the owner prior to deadline.
   Retain actual before/after cleanup and a working replacement generation.
   At the original due point there must be no old-generation application
   attempt or statement effect. Separate this from once-only listener
   removal and from the separate held-request force check.

Use the existing four modes and upstream-first policy. For each use
a fresh known guarded fixture, exact nonstatic counter, archive and
terminal shutdown. No new tool, source policy, time mocking, or
product-specific fixture exception is needed.
