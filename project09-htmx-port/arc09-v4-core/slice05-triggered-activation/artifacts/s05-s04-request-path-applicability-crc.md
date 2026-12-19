# S04 request-path evidence applicability to c7

The source comparison is between S04 commit `2ab251bfe6dae0bb24b2401edfd5d96bd8cf1b76`
and c7 commit `c7c7064e8c9e46f604854c210be465c3cc801176`. The product change
is `lib/htmx/v4-runtime.lykn` plus the new trigger parser and its test. The
S04 `issue-request`, confirmation, timeout setup, `parse-interval`, and
request disable/enable path are unchanged in the source diff. The request
dispatch path is materially replaced: new `on-trigger`/`initialize-triggers`,
new process/init ownership, and new trigger-aware cleanup. The cancellation
helpers also now derive their element from the actual event's `currentTarget`.

Consequently, S04 native request-body, confirmation, timeout, response and
resource evidence remains useful for the unchanged request-core behavior. It
does not prove the new listener dispatch, timer, poll or observer semantics.
Current c7 S2, finite SSE, response, lifecycle-controls and queue regressions
exercise the current initialized default/explicit trigger paths and retained
request lifecycle through actual browser actions. Their specific lane
denominators remain bounded; these runs do not execute timed triggers,
interval polling or viewport observers.

No duplicate rerun of an unchanged S04 request-core case is indicated solely
by this source diff. Every planned S05 delay, throttle, `every`, load, cleanup
of a pending trigger timer, and intersection/revealed cell remains a new
current-c7 native obligation if included in final S05 acceptance. A S04
request timeout handle is not evidence for any trigger-spec timeout/interval
or `IntersectionObserver` behavior.

This is source-scope applicability, not a test gate or acceptance claim. The
separate timed/viewport readiness note retains the matched-root diagnostic
limit and no-native-evidence boundary.
