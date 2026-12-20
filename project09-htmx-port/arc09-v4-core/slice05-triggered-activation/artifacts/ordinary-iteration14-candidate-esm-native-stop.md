# Iteration 14 candidate ESM native stop

Actual source 62a7f808 on codex/project09-arc09-core. Root08, pinned candidate
ESM, port 8173, PID 43033, nonce s05-ordinary-cesm14. Upstream ESM and
upstream classic already passed all 14 cases with this same served fixture.
The in-app browser observed candidate ESM t01–t11 terminal PASSs.
Original cumulative app attempts and accepted arrivals both followed 0, 1,
2, 5, 6, 8, 11, 12, 16, 18, 23. Strict prefixes and original health/view/full
headers and bodies are in the matching t01–t12 directories.

Candidate first document displayed the prelude and actual module entry,
exposed the six-field extension API HCON/attributeValue/htmxProp/
triggerHtmxEvent/parseTriggerSpecs/onTrigger, and reported real body-process
readiness. Browser asset inventory recorded actual loaded resources from
all six candidate modules: mod.js, runtime.js, v4-runtime.js, v4-hcon.js,
v4-request-queue.js and v4-triggers.js. A first read-only attempt to access
the Performance API was unsupported in the DOM scope. The native asset
inventory supplied the observation without navigation, network probe or
replayed input. The first actual parser case retained 45 inputs, 44
structured outcomes, the exact primitive Error string, two trusted clicks
and one real listener callback. Case t03 showed genuine cleanup,
correct awaited receiver/type/detail, Error count1 and Symbol delta0,
no console and one GET200. G4 trusted Control contextmenu, 502.2ms measured
quiet then one authorized fallback, with one application request. E2 first
blur after 46.4ms, second delayed config after 502.6ms, actual Tab for three
trusted keydowns and two trusted blurs, paired raw 2/2 views from at least
653ms apart, and fixed native config count2 while unfocused. Case t11 had
three checkbox and two trusted checked radio clicks, actual name
e3-radio/value yes, each real GET200.

At t12, all three trusted native inputs were performed once, in order.
Times are the page clock, rounded to one decimal millisecond.

| Time | Native input or fixture observation |
| ---: | --- |
| 198.6 | `e4-first-loser`, source `e4-first`, no config/request |
| 468.0 | First winner configured the only GET `e4-once` |
| 469.7 | `e4-first-winner`, source `e4-first` |
| 474.3–476.9 | HTTP 200, request/swapped/finally |
| 749.7 | `e4-second-winner`, source `e4-second`, no new config/request |
| 1015.5 | Trusted Validate click, once |
| 1024.8 | `FAILED: Error: E4 requires losing guard, first winner capture order, and a later source after once removal` |
| 1026.8 | Exact one terminal-failure retirement |

Result element displayed `e4-once-capture:/trigger/app/e4-once`. Browser
console was empty. Last raw health 24 attempts/24 accepted/51 controls/
12 runs. Scoped view 1/1, ordinal[0], responded-0, failed true,
failureRetirements1, no holds/timers/errors. Prefix 23→24 on each app array.
No later or repeated browser actions after this failure. Candidate ESM
t13/t14 and candidate classic were unrun.

The native upstream E4 traces include initial body process events and
`after-init` for `e4-owner`. Candidate starts with only `extension-init`
and `ready` with bodyProcessSeen=true, so the host trace never sees the
startup after-init event. The candidate module import initializes the
non-loading document immediately (frozen `candidate/v4-runtime.js`
1632–1641) before its entry calls activateTrigger. The prelude can
retain that body-process event. Upstream ESM defers initialization in
the non-loading branch (frozen `upstream/htmx.esm.js` 177–181); the actual
upstream classic also exposes the initial event to the host. Exact host
`trigger-host.lykn` 559–560 installs E4 phase probes only inside the
after-init listener. Its readiness scan in 386–390 recovers already
powered nodes' trigger instrumentation but omits E4 phase probes. The
three real clicks and HTTP behavior are native evidence. The private
array contents and phases were not directly printed or inspected.
