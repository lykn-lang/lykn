# Iteration 07 independent source CRC

## Identity and emitted bytes

The reviewed clean commit is `bd4b047bd99a03470fd5d33dcb25f428cfaafd31`, tree `b990190d51051763291d39bd6835368ef3a3034c`, with one changed path: `lib/htmx/v4-runtime.lykn`. I independently matched source SHA-256 `31fe3b7e206d06a861f7e144c6f84282938f02538cc9267dfbdf9f45d8588f7c`, saved normal emission SHA-256 `1a9f71e51169535c33765bbd1ce0e91581579cfb05b1247ff2694fce8b8d9aa0`, and the current example-root `target/lykn/build/htmx/v4-runtime.js` to that pair.

## Branch and scope review

The new connected non-body branch is limited to textContent and the four normalized placement styles. It preserves the empty-data/`swapEmpty:false` skip while keeping the existing delete exemption. TextContent snapshots actual incoming fragment children, cleans only powered target descendants in order, then assigns the original fragment’s text. Placement uses actual Node references/receivers: target.before, firstChild.before or target.append, target.append, and nextSibling.before or captured parent append. Outer placements guard the captured parent. No extra post-delay connectedness check was introduced.

The insertion-only `try/finally` removes the swapping class once. The original task and target are retained for the existing per-task before/after-settle hooks; `newContent` and the settle-task array are shared references. Empty settle-task lists do not add an unconditional wait; if hooks append real settle work, the captured delay is used and a nonpositive parsed value still crosses the native await boundary. Existing delete/outerHTML/innerHTML/custom tails, Promise.all aggregation, and source-rebound flow remain separate. I found no blocker in the bounded branch review.

## Gate evidence and limits

The author return `/private/tmp/lykn-p09-s06-cc07/author-return.md` records final Lykn source check/lint/build, emitted Deno check, and unchanged host unit 2/2 passing. It also retains the initial parse failure and initial unit write-permission failure, the aborted escalated retry, and the corrected successful attempts. The final source check/lint/build/unit results are transcript-backed; Deno check streams are retained. I did not rerun these gates. This review authorizes the clean-head Make check; it does not assert its result or any new native browser behavior. Timing equivalence, body/general target edges, transitions and the remaining RF owners stay open.
