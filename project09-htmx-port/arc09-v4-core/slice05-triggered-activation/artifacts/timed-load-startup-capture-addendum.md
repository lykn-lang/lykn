# Startup-load capture clarification

This addendum supplements, and does not replace, the independent CRC at
`/private/tmp/s05-timed-load-iteration16-crc.md` (SHA-256
`294a490c8d3df51c674366c13577a3c6e277ad0c3cfd0d9a5a32e437f5446e10`).

The exact first-config snapshot in `trigger-timed-prelude.lykn:64–71` stores
ctx, request, source/sourceId, sourceEvent and raw response only. It retains the
event object reference but does not snapshot `sourceEvent.target` or
`sourceEvent.currentTarget` at config time. The later phase record at
`trigger-timed-prelude.lykn:79–88` records event type and identity booleans,
not those two fields. The host's startup special-case config validation
(`trigger-timed-host.lykn:575–584`) checks one config per immediate/delayed
source and does not check event target/currentTarget.

Therefore the narrow startup-load prospective correction needs both parts:
capture scalar `sourceEvent.type`, target-null and currentTarget-null at the
first config for each of exactly `tt-load-immediate` and `tt-load-delayed`,
keyed by the actual ctx; then assert those values in the host. Retain the
separate ctx/sourceEvent reference check, strict dispatched-stimulus/every
lanes, later same-event lifecycle check, and distinct load-guest witness. A
finalizer-time read of the retained event's mutable fields is not equivalent
to an at-config observation.

Source binding remains commit `3c1bd9c1d904c55d940bf955ea144652cb0ca9f4`;
no source or fixture edit, replay, helper, or browser action was performed.
