# Root IAB recovery run through w03

Source `bcafed3a4eebf09d6028cc9f1bb522d5510e7337`, upstream ESM root04,
port8163/PID63575/session51073, nonce `s05-ordinary-uesm10`. Actual served
host JS `9ff7ce29c74078937a9edb56583c01fb88d567ac42d862380e25af6fea81b603`.
Exact guard originals and per-row original health/view/full headers and
bodies under sibling `root-guard/`, `w01/`, `w02/`, `w03/`. Pinned real
prefix verifier returns 0→0, 0→1, 1→1 for both attempts and arrivals.

## w01 parser-corpus, tab1

Actual connected `trigger-on-trigger` outside TEMPLATE initially disabled,
ready upstream4.0.2, bodyProcessSeen true and 15 actual extension keys. One
trusted corpus click produced 45 actual readouts across 44 pinned cases,
44 structured successes and the exact expected string `unterminated:click[ctrlKey`.
Native listener installation retained the same node, listener count 1→2,
capture true/passive false. Two trusted clicks at 18231.9/18513ms, exactly one
trusted callback with same target/currentTarget at 18229.9ms, then one
Validate at 18797.1ms. The fixture emitted one scalar `case-passed` at
18809.7ms, recordCount59, followed by visible `PASS: upstream-esm / parser-corpus`.
Original health0/0/control4/runs1; exact view zero scoped/global apps,
zero timers/holds/failures. Error/warn console empty. The complete literal
browser DOM trace was returned verbatim in the IAB tool transcript.

## w02 targetless changed-load, tab2

Connected live control outside TEMPLATE. One trusted `e6-run` click.
Native TypeError `Invalid value used as weak map key` at WeakMap.set and
the actual upstream trigger handler; connected bad control, config/app
attempt/arrival/after-init all zero for the failing branch. Separate plain
load had one config, HTTP GET200, after-init, successful response, swap and
finally. Validate produced one `case-passed` recordCount21 and visible PASS.
Original health1/1/control10/runs2; exact view one scoped arrival/attempt, R0,
ordinal0, no holds/timers/failures. Empty error/warn console. Complete pre-
Validate trace and final records returned in the IAB tool transcript.

## w03 L1 force then ignore, tab3

Connected live `l1-run` outside TEMPLATE, ready4.0.2, actual body process,
empty initial error/warn console. Exactly one trusted l1-run click at
5088.2ms. Disconnected root skipped, ignored root/nested nodes unpowered,
one cancelable before:process veto, successful direct-root retry, and later
powered nested action/guest statement with `active` marker. The actual force
path fired paired before/after cleanup on the probe plus nested action and
guest. At after:cleanup for the probe, at 5100.9ms, the fixture recorded raw
`_htmx` present, `statePresent=false`, `poweredMarker=false`. The real DOM
after force showed the probe still connected and ignored with no marker,
no later positive control and disabled Validate. Terminal text was `FAILED:
Error: force cleanup did not run before hx-ignore and delete raw _htmx
afterward`. One captured `terminal-failure-retired` control at 5109.2ms.
The exact failure view has failed true, failureRetirements1, scoped0/0,
global1/1 with same baseline, no held ordinals/timers/errors; health at
cutoff was1/1/control14/runs3. No error/warn console diagnostic. Full raw
browser trace in the IAB tool transcript. No positive l1-parent, Validate,
reload, retry, later case or later mode.

## Static confirmation

Pinned upstream `src/htmx.js` 935–943 calls force cleanup before the ignored
root guard. Lines 1007–1024 perform before:cleanup, remove the powered
marker at1021, fire after:cleanup at1022, and force-delete `_htmx` at1023.
Candidate `lib/htmx/v4-runtime.lykn` 739–759 has the same order statically.
The fixture requires its actual `after:cleanup` snapshot to have the
powered marker present at its immediate guard and again in the L1 finalizer.
The runtime observation shows the upstream ordering and triggers the wrong
oracle. This does not establish a native candidate result or verify the
later guest/request phase. No corrective edit was made after the stop.
