# Independent in-app browser and engineering receipts

2026-12-14. Browser uses the actual loopback Lykn HTTP fixture and native
clicks in the ChatGPT in-app browser. Each page records DOM/events and reads
the actual HTTP receiver. Separate direct receiver reads corroborate counts.
Upstream htmx 2.0.11 comes from commit
`fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`, served asset SHA-256
`d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`.

## Preliminary selectors

Source `fd1e256afcf75efc8221096784c8abb511dd0ad7`, verified Arc03 source branch.
CC preflight pinned the generated runtime SHA-256
`adffe3ab13df638f32f5574d07961aee5c8b2399377b80607fb4e5824b659914` and
actual ESM module SHA-256
`89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`.
Browser used upstream and actual ESM for this packet. The fixture served from
`http://127.0.0.1:8116/case`, and I read that server's `/counts` after leaving
both modes' pages. I first navigated to the fixture root, which returned 404
before any click, then used the fixture's actual `/case` route. The six pairs
below represent 12 native clicks and 12 independent count reads.

| Case | GET count in each mode | Observed in both modes |
| --- | ---: | --- |
| `query-order` | 1 | `HX-Target: section-target`, SECTION contains `mutated-response` and the earlier CSS node remains `untouched-css-first`. |
| `query-closest` | 1 | Closest DIV contains `mutated-response`. The DIV has no ID and the receiver reports no HX-Target header. |
| `query-find` | 0 | `htmx:targetError` on `run-response` with selector `find <div/>`. The fixture had no matching descendant, so this is a negative witness only. |
| `query-next` | 1 | `HX-Target: swap-target` and its DIV contains `mutated-response`. |
| `query-previous` | 1 | `HX-Target: previous-target` and its H1 contains `mutated-response`. |
| `window-target` | 0 | `htmx:targetError` on `run-response` with selector `window`, target unchanged. The generic value is rejected at the request target boundary. |

The eight observed requests were GET with HX-Request true, HX-Trigger
`run-response`, no body, and the correct current fixture URL for their mode.
Canonical `make check` exited 0 on this exact commit in a disposable checkout
with clean tracked status after the run, including 482 documentation tests.
Log `/private/tmp/lykn-p09-a03-gate.ssmkTR/s02-fd1e256a-preliminary-make-check.log`.

## Positive and negative descendant selection

Exact source `2ebc3d2142d8392e8185349dd968f19437907818`; no packaged runtime
byte changes. Served observer SHA-256
`8414ce9de039dfae6baf312fe337e569c5804913a5332b384a8c21cc149623ab` and server
`a2c8e73f89b91ec79b788ed1c6dca7b9052d8b3ed3877b6854704aa86b435d03`, reported by
CC's exact HTTP preflight. Four native clicks and four direct counter reads.

| Case | GET count in each mode | Observed in upstream and ESM |
| --- | ---: | --- |
| `query-find` | 1 | A DIV initiates `find <span/>` and receiver records `HX-Target: find-target`. AfterSwap and direct DOM agree on `mutated-response`. Competing descendant stays `untouched-find`. |
| `query-find-miss` | 0 | BUTTON has no matching descendant. `htmx:targetError` records `find <span/>`; no swap. |

## Inheritance and swap consumers

Exact source `1c3aaea63fd488da95505192a02602e43274a0b4`. CC verified served
runtime SHA-256 `bca9d9dfb1b34e3609916e7a50df83e10a78f8df7d71d1136182077913ecbf56`,
mod `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`,
classic bundle `855226ff88779e610485648cd9a384ca8ba9974bdbeefd6d089adfedb0eb9b27`,
observer `bdc916851d1fa057d29f61c87ae8887514ca96a61debec5193515b6a6a799fc2`,
server `437b159d73d3c322a5aafa4ee0ef3d6140551a46816f26bedbcf7e2c6fad066a`.
The following 11 native action pairs yielded equal results in upstream and
ESM. All 22 actual receiver reads report exactly one GET with HX-Request true,
HX-Trigger `run-response`, the target shown below and no request body.
The browser confirmed selected-only responses contain `#choice` and omit
`#unselected`; full responses retain both. For selected inner swap,
`#choice` is a child of `#swap-target`; in selected outer swaps it is a child
of `#fixture-main` and the original swap target is gone.

| Case | HX-Target | Result in both modes |
| --- | --- | --- |
| `inherit-default` | `swap-target` | Inner swap, selected only. |
| `inherit-disabled` | `run-response` | Action receives full content, parent target stays initial. |
| `inherit-all` | `swap-target` | Outer replacement, selected only. |
| `inherit-named` | `swap-target` | Inner swap, full content. |
| `inherit-bad-name` | `run-response` | Action receives full content, parent target stays initial. |
| `inherit-multiple` | `swap-target` | Outer replacement, full content. |
| `disinherit-baseline` | `swap-target` | Outer replacement, selected only. |
| `disinherit-single` | `swap-target` | Outer replacement, full content. |
| `disinherit-multiple` | `swap-target` | Inner swap, full content. |
| `disinherit-all` | `run-response` | Action receives full content, parent target stays initial. |
| `disinherit-own` | `swap-target` | Outer replacement, selected only. Own attributes apply despite own disinherit wildcard. |

## Extended selectors and open shadow roots

Exact source `1a64a514202d6c6c03d9b6ba1a3576b7aba36cdf`, with unchanged
runtime, mod and classic bundle hashes from `1c3aaea6`. CC preflight verified
fixture server SHA-256 `2f6d7297bdc25c90dd1b9bfd6a1a9df7342f0449015adab2a9a4331512075564`,
observer `f8087399ed8efdb635adb5501c062095a7e8be3799122d0b612738cf1a047177`,
ESM driver `f353de39de12e0e33e74191fce0e464eb082fbd9f8546b3ddae401d465df9cfa`,
and global driver `48b9a95acd51d841956b7a00807fea6caf16a2c98d6f9e622e808be75a080e18`.
The 13 mode pairs yielded 26 native clicks and 26 direct receiver reads.
Each read reports one GET, HX-Request true, correct action ID and no body.

| Case | HX-Target | Observed in upstream and ESM |
| --- | --- | --- |
| `target-parent-css` | `swap-target` | Response swapped into the source sibling via an inherited CSS attribute. The historical route name overstates the fixture: this did not exercise the source's actual CSS-selected parent. |
| `query-closest-wrapper` | `query-owner` | The closest matching DIV receives the response. |
| `query-find-plain` | `find-target` | First matching descendant receives the response and `find-competitor` stays `untouched-find`. |
| `query-inner`, `query-inner-wrapper` | `inner-target` | Selected inner DIV receives the response and `inner-competitor` stays `untouched-inner`. |
| `query-next-wrapper`, `query-next-plain` | `swap-target` | Following target receives the response. |
| `query-previous-wrapper`, `query-previous-plain` | `previous-target` | Preceding target receives the response. |
| `shadow-local` | `shadow-local-target` | Marker in the open shadow root. Outer target stays initial, host light DOM stays empty, and action text stays Run. |
| `shadow-global` | `swap-target` | Outer target receives marker. Local target stays initial, host light DOM stays empty, and action text stays Run. |
| `shadow-host` | `shadow-host` | Marker is a direct child of the host in light DOM. Open root, local target and shadow action remain present and unchanged. |
| `shadow-host-noinherit` | `shadow-action` | Action retains both selected and unselected response text. Neither the outer target nor the local shadow target changes. Host's target, selection and outer swap policy do not cross the boundary. |

The next/previous swaps above verify target selection under the listed actual
markup. Exact untouched competitors for the upstream declarations require a
separate witness.

## Actual parent and competing siblings

Exact source `0b02925c697febde04533ad1cc0bb45b56187764`. Browser-ran frozen
fixture source SHA-256s were observer
`a5f97c0303f54044ee69fff0e954faf5c36caa3ded06f918c91b0de7e8ef806c` and
server `3b21815565884dbcc9f9fe17010fc69ac35e2bdb6de2300c2703c2a1378f3381`.
I directly fetched the served observer and independently matched its SHA-256
`6733a26b03b0bf234c50a2438a94abeefa77f7f055ff45b57c86b64b43ea03a8`.
CC reports compiled server SHA-256
`ba4e7adfb13b76a5b976c9415cae4238647f119314e9b5f03945bbce6141c675`.
The package bytes were unchanged from `1c3aaea6`. All seven rows below
were observed separately in upstream and ESM, for 14 native clicks and 14
independent reads of one GET each with HX-Request true and no body.

- In `target-parent-css`, direct pre-click DOM confirmed the actual BUTTON
  parent is `target-parent` and the button owns `hx-target="#target-parent"`.
  HX-Target and the swapped parent matched. Unrelated `swap-target` stayed
  `initial-target`. This supersedes the earlier sibling-shaped parent fixture.
- In `query-next`, `query-next-wrapper` and `query-next-plain`, the action
  owns `next div`, `next <div/>` and `next` respectively. All reached only
  `swap-target`; the matching DIVs on either side of the selected area retain
  their distinct `untouched-before` and `untouched-after` text.
- In `query-previous`, `query-previous-wrapper` and `query-previous-plain`,
  the action owns `previous div`, `previous <div/>` and `previous`
  respectively. All reached only `previous-target` while
  `previous-before`, `previous-after` and `swap-target` remain unchanged.

## Source-shaped disinherit topology, precedence and live target updates

Exact source `268508ba95b5eaaa7cbbd763fa9c14b125a63d4a`, runtime, mod, and
classic bundle unchanged from `1c3aaea6`. All 19 native clicks had a matching
direct receiver record of one GET, HX-Request true, HX-Trigger `run-response`
and no body. Seventeen DOM observations met the planned assertions.

| Case | HX-Target | Observed |
| --- | --- | --- |
| `source-disinherit-baseline` | `cta` | `snowflake` is the action's only child, text `Hello world`. Original `cta` and outer response wrapper are absent. Upstream and ESM. |
| `source-disinherit-single` | `cta` | Action children are `unique` then `cta`. Full response includes nested `snowflake`, and the original `cta` still reads `Click Me!`. Upstream and ESM. |
| `source-disinherit-multiple` | `cta` | Action's only child is original `cta`, now containing `unique` then nested `snowflake`. Upstream, ESM, genuine classic bundle. |
| `source-disinherit-all` | `run-response` | Original `cta` gone. The action's only child is `unique`, which contains `snowflake`. Upstream and ESM. |
| `disinherit-own` | `container` | Both modes removed `container`, but expected `snowflake` was absent. The fixture matches `disinherit-own` twice and sends its earlier generic response with no `snowflake`. Withhold acceptance of this exact source-shaped assertion until a clean fixture replay. The earlier bounded own-attribute case retains separate evidence. |
| `two-level-inherited` | `inner-target` | Closer ancestor supplies target. Inner changes, outer and local remain initial. Upstream and ESM. |
| `local-override` | `local-target` | Request element's own target wins. Local changes, both ancestor targets remain initial. Upstream and ESM. |
| `unset-target` | `run-response` | Action changes while original outer target stays initial. The farther ancestor lacks a target attribute, so this does not distinguish a terminal unset from continuing the search. Upstream and ESM. |
| `late-target-mutation` | `new-target` | Waited for actual load handler to set a new inherited target without calling process. Only new target changes, old target remains `initial-old`. Upstream and ESM. |

Standalone `make test-suite` and canonical `make check` each exited 0 on
this exact source, with 1,662 tests and 76 steps, and 482 documentation tests
in the canonical check. Standalone suite began with `target/lykn/dist` absent.
Final Git tracked status was clean. Logs
`/private/tmp/lykn-p09-a03-gate.ssmkTR/s02-268508ba-no-dist-test-suite.log`
and `/private/tmp/lykn-p09-a03-gate.ssmkTR/s02-268508ba-make-check.log`.

## Corrected same-element case

Exact source `ed5888b95406f6746b9c88750b6f0f8221f7088b` removes the stale
duplicate response. CC pinned the corrected compiled server SHA-256
`188d6cc0b700c2d2604dcc65640dda4a72b27fcda41275cb3d0fc9a3614b19a7`,
with unchanged generated runtime, mod, observer and classic bundle.
Fresh `disinherit-own` counters began at zero. Before each click the BUTTON
had one child, `container`, plus its own `hx-disinherit="*"`,
`hx-select="#snowflake"` and `hx-swap="outerHTML"`. After each click the
same BUTTON ID remained, containing only `snowflake` / `Hello world`;
`container` and `unique` were absent. Direct HTTP reads showed one GET in
each mode, HX-Target `container`, HX-Request true, action `run-response`, no
body. Upstream and actual ESM matched. This passes the exact assertion held
after the previous two clicks against the incorrect fixture response.

The scoped browser record totals 99 native clicks plus corresponding HTTP
reads across the frozen attempts. It preserves the two mismatches for the
old response fixture as failures and distinguishes successful negative controls,
limited assertions and corrective replays.

Exact `ed5888b9` standalone no-dist `make test-suite` and canonical
`make check` exited 0. The standalone suite began without
`target/lykn/dist`, reported 1,662 passed and 76 steps, and the canonical
run reported the same plus 482 documentation tests. The checkout was clean.
Logs `/private/tmp/lykn-p09-a03-gate.ssmkTR/s02-ed5888b9-no-dist-test-suite.log`
and `/private/tmp/lykn-p09-a03-gate.ssmkTR/s02-ed5888b9-make-check.log`.

## Disinherit stops traversal before a configured farther ancestor

Exact source `388ce36794c6cf5127f8db61d6faa3ad1a717d96`. Compiled server
SHA-256 `2c9aa02a84c6fd24d08cc15abf4fb3f6da941b5de81d33a1358e0f105ab4515f`,
per CC preflight, with unchanged product runtime and mod. Both mode keys
began at count zero. Direct pre-click DOM confirmed the action has no own
target, the nearer MAIN has `hx-target="#swap-target"` and
`hx-disinherit="hx-target"`, and the farther SECTION has
`hx-target="#outer-target"`. Each click changed only the action and left
both distinguishable target nodes at `initial-target` and `initial-outer`.
Independent receiver reads show one GET in each mode with HX-Target
`run-response`, HX-Request true, HX-Trigger `run-response` and no body.
This establishes termination by the disinherit rule under an actual competing
ancestor, rather than merely exhausting ancestors. The test used an
`hx-disinherit` attribute, not a literal `hx-target="unset"` value.

With these two replays the total is 101 real browser clicks and 101 independent
receiver reads across the documented snapshots.

## Exact final engineering gates

The independent disposable checkout was clean and detached at
`388ce36794c6cf5127f8db61d6faa3ad1a717d96`. I moved its previous generated
dist aside, checked that `target/lykn/dist` did not exist, then ran the
standalone real `make test-suite`. Exit 0, 1,662 passed, 76 steps, zero
failures. Canonical `make check` then exited 0 with the same test suite and
482 documentation tests passing, plus repository build/lint and other
checks in the real recipe. Tracked checkout remained clean at the same
commit. Logs
`/private/tmp/lykn-p09-a03-gate.ssmkTR/s02-388ce367-no-dist-test-suite.log`
and `/private/tmp/lykn-p09-a03-gate.ssmkTR/s02-388ce367-make-check.log`.
These engineering gates are evidence for this exact commit. The browser
comparison remains a separate scoped witness for the behaviors listed above.
