# S06 iteration 01 runtime CRC

## Frozen inputs

Reviewed the saved pair at `/private/tmp/lykn-p09-s06-cc01/final-pair-04/`.

- `source/lib/htmx/v4-runtime.lykn`: `68013ca4e7e97d0b0b518701657bdfb02b1b652ed97830802a42ad15430ca026`
- `source/examples/htmx-v4-host/fixture/response-host.lykn`: `73116ba81bbc8e32455212dada46119321447b33f65196efaab4470af46508d5`
- `output/runtime/v4-runtime.js`: `a3a39217c8ab05356c65bab9b658a25fbcead0d0d94db9cca0d6ed4c84230e04`
- `output/host/response-host.js`: `4c169772d7d2906f099129d0999321f3b494d74945be939856050d023e570936`

The reported clean commit is `2d200bd3dc54aa5cc6a4a3b4bc492bb439f1e37b`, tree `0d34a575bf288b8e2442f777940595ccdddac06d`. This is a source/emission review, not an independent run of tests or browser behavior. Author-reported focused checks, lint, build and host unit 2/2 remain attributed to the author.

## Review result

The outerHTML helper consistently uses unwrapped native DOM targets for `classList`, event dispatch, insertion and `task.target`. It snapshots the fragment's child nodes before moving them, captures the raw settle setting before hooks, inserts before and removes the original target, then retargets to the first inserted Element or the original parent. The caller awaits the helper before the existing source rebind and `after:swap` event.

The helper clears the enclosing swap-target cell before insertion. Its own `finally` removes the swapping class from the current target; the enclosing swap `finally` therefore does not remove it from the original target a second time. This remains true on insertion/cleanup exceptions. The host's reserved-style success oracle checks status, connected replacement, removed original target, unchanged `ctx.target`, connected source button, exact response content, and zero error counts.

No additional blocker was found for the bounded comparator: connected non-body outerHTML replacement with no settle tasks. This does not establish full settlement parity. In the emitted helper, a nonempty `settleTasks` branch skips the await when `rawSettleDelay` is falsy/zero, while the pinned upstream waits on `setTimeout(..., 0)`. That scheduling difference remains explicitly unmeasured and deferred under RF04; it is not a new correction request for this bounded review.

## Limits

No native/browser run or full Make run was performed by this reviewer. Pair01/03 were superseded diagnostics. This receipt does not claim broad outerHTML lifecycle or settle-task parity, nor close S06 requirements beyond this source/emission review.
