# S06 iteration 01 runtime CRC addendum

Preserves `/private/tmp/s06-iteration01-runtime-crc.md` unchanged.

Correction: the pinned upstream does **not** wait on a zero-delay timer in this branch. At upstream `src/htmx.js:1544–1549`, the timeout helper returns `undefined` when the parsed time is `<= 0`; the caller at `1493` still awaits that result, yielding a native microtask boundary without scheduling a timer. The reviewed emitted helper omits that await when `rawSettleDelay` is falsy/zero. The RF04 scheduling difference remains deferred and unmeasured; only the description of the upstream boundary is corrected here.
