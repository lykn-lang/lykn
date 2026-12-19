# S05 initial source seam: listener currentTarget

2026-12-18. Companion to issued `cc-prompt.md` at planning004ac287. Root supplied
this source-grounded detail during initial author intake. CDC checked the exact
pinned source and three test bodies. It remains the same initial three-path
production assignment, zero S05 review returns, no new feature or file owner.
Same explicit Sol6.1/high CDC and distinct Luna6/high CC/CRC, root sole IAB.

Pinned b3ad `src/htmx.js:709–732` derives modifier-link and default cancellation
from the actual native `evt.currentTarget`. Optional closest access permits a
nullable/non-Element currentTarget, including document and deferred callbacks.
The logical request element remains `ctx.sourceElement` for request/attribute/
queue/form processing. Do not substitute it for listener currentTarget in these
two event predicates. Existing candidate helpers currently take logical source
and event and therefore need adjustment within the already-owned runtime seam.

`__onTrigger` first applies actual native default cancellation at source803–804,
before from/target/filter/timing. The eventual request handler independently
checks modifier-link then cancellation at source476–478. Preserve both phases
and their actual event lifetime. Delay/throttle callbacks may see currentTarget
cleared by native dispatch completion. Do not manufacture or persist a replacement
currentTarget. Keep logical source and event target as separately recorded fields.

Pinned end2end/cancel-behavior.js declarations259/277/295 construct MouseEvent
with ctrl/meta/shift and bubbles, omitting cancelable:true. Their false
defaultPrevented result alone cannot discriminate whether preventDefault ran.
Retain those source witnesses in the owner annex. The later native fixture must
pair them with actual cancelable/native click evidence, calibrated upstream
first, and retain the actual result. No assumption that the three source titles
guarantee a corresponding trusted/cancelable browser outcome is authorized.

No extra first-tranche browser/server/fixture work follows yet. Authored helper,
fixture, validator, JSON and orchestration logic stays Surface Lykn. No Python
execution, hand-JS/Node/Ruby/Fennel/jq/shell program, fake host/event currentTarget,
mock DOM/Fetch/clock/service, or generated edits. Legitimate actual browser event
stimuli remain distinct from a substitute event/host behavior implementation.
Current source ownership and all original acceptance/gates remain unchanged.
