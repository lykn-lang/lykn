# Iteration 05 independent source CRC

Clean source HEAD is `2f698487d8f9523691b061a9a631fe7ebf0155af`, tree `a761a51c427356754dfa122d6ba4fef6607cc74d`. The only source change is the authorized 17-insertion runtime path; the reviewed source and normal emitted bytes are unchanged from pair02:

- `lib/htmx/v4-runtime.lykn`: `963a9f1bf0d3793c1e245d3bd394aaa7988d2b8b8cb1d61ecce5242cd58f34b1`
- `target/lykn/build/htmx/v4-runtime.js`: `dcd6608cd77f1d7d760750962110e606947c48e0697c7303a3d1e2973d761429`

## Independent source/emission disposition

No deterministic blocker found. The connected non-body `delete` branch is admitted before the existing empty-fragment/`swapEmpty:false` guard. It adds the target’s swapping class before interval parsing/await. A truthy raw delay with parsed value greater than zero uses a real timer; a truthy nonpositive or invalid parsed result still crosses an await without scheduling a timer. After the wait it checks the live `target.parentNode`, invokes `cleanup(target)` without force, then removes through a fresh parent read and returns the original target. It does not retarget the task or enter insertion, settlement, custom handler, or class-finally-removal logic. Missing/disconnected/none and existing body-delete cases continue through the prior gates. The aggregate `Promise.all` and outer swap flow are unchanged.

This is the source/emission disposition only. Author reports focused source check/lint/build, emitted Deno check, and the unchanged host unit at 2/2 pass; formal raw gate evidence is being preserved separately. Canonical full `make check` is in progress and is not claimed here. No browser/runtime acceptance is claimed.

## Timing boundary

The selected caller supplies no swap delay, so the new optional-delay behavior is source-reviewed but not exercised by this iteration’s native case. For the existing runtime interval semantics, `parseInterval` returns undefined for invalid values; pinned upstream `timeout` returns undefined when the parsed interval is not greater than zero, and its caller still awaits that result. This implementation preserves a native await boundary for a truthy raw value that parses nonpositive/invalid, while adding no timer. No timing equivalence claim beyond that static branch comparison is made.
