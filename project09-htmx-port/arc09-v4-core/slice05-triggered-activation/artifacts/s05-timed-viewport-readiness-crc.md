# S05 timed and viewport source readiness

Compared pinned upstream commit `b3ad39a947fe6ee48dd5e9958959e24964dac430`
(`src/htmx.js` SHA-256
`479f2bebbfaae2d6c20579b21adc38fdfcd21215842fa4faa78180764265095b`, source
734–866) with the c7 candidate emission `candidate/v4-runtime.js` SHA-256
`8a1bc2cae14ad803daf2c1296fab24b72aee9b80d285e54fc918d57758fc8ed8` from
reviewed stage02. Inputs: timed plan SHA-256
`640e6c06d2a83776ee8f032522e8b13677d1ca1b28fd60b457c8dbb29c12cbb2`, viewport
plan `b968863210590eaf38190c926d5f2e87bfe1baa5b3cb6885d46cd02e71fd8589`, and
later-plan disposition `cf25ad528aeb125b66365b1a9bb88c15ffa13cf21edab124b5be4d50f36ff957`.

## Readiness findings

The ordinary planned timing branches align with upstream: delay replaces the
pending timer for a spec; throttle leads once and stores the last trailing
event; a later non-`every` event clears sibling delayed timers and trailing
event values; `every` intervals self-clear on a disconnected tick; load runs
through the same guarded callback; cleanup clears interval, delay, throttle
handles and disconnects retained observers. Force cleanup deletes `_htmx`
after resource removal, allowing a fresh generation on later process. The
plan's direct-remove poll case correctly waits multiple intervals before
reinsertion; an early reinsertion could bypass the disconnected interval tick.

The upstream viewport oracle was corrected in the preserved disposition.
Upstream checks `entry.isIntersecting` and does not manually compare
`intersectionRatio` to `threshold`; the candidate likewise emits the public
`intersect` from true entries and disconnects `revealed`. The plans correctly
preserve native passive-observer batches separately from product events and
stop treating the historical quarter-visible false result as an invariant.
Valid explicit roots, margins, thresholds and the true/false/absent callback
branches remain measurable with the stated root/observer/event observations.

One confirmed edge difference is outside the positive planned root cases:
upstream resolves `spec.root` with `__findOrWarn` and emits a warning if no
root matches. The candidate resolves with `findAllExt` and sets
`options.root` only when a match exists, so an unmatched selector silently
uses the default viewport root. All described viewport lanes require a
matched explicit root; this does not block those lanes, and they must not claim
unmatched-root warning parity. Preserve it as the existing selector/logging
ownership cross-reference rather than expanding these timing/viewport cases.

No additional confirmed executable blocker was found in these branches. This
is a static readiness note only; no native timer, polling, or viewport
acceptance is claimed.
