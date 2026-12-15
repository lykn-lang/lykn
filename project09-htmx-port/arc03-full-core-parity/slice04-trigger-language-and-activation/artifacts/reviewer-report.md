# S04 independent reviewer report (provisional)

**Disposition:** independent engineering review only. All six TR ledger rows remain open. This report records a bounded source and package review, not ordinary-trigger runtime acceptance, and does not close any portion of the 45-trigger plus 15 shared-activation denominator.

## Scope and source provenance

I reviewed the immutable upstream contracts at `fa978b24e75fb03c137bf2cdae4fef0e711cf8a1` against the S04 source branch `codex/project09-arc03-core-parity-verified`. The accepted S03 entry is `57b91ad06525380c4a8bb2a841a5bc4360663f16`. The first S04 runtime checkpoint was `c0c16b972f6974e1f0d617e5871e9f9f500f9d15`; the first scoped fixture/runtime candidate was `185c7f2dbf1ca8ff3ff7bc8d6471560209a66f92`.

The c0 runtime source SHA-256 was `a0a3d7380c1ad4be7ee5508af26621cb8024456689fc960753424321723bb391`. The three findings below were observed against c0 and are corrected in 185c. The c0-only package hashes are predecessor evidence; they are not substituted for the updated 185c package proof below.
The 185c runtime source SHA-256 is `6cec21a2646fa4f1c9f5388a411a60811658b51946fad3579b413734d083f13b`; its independently staged runtime bytes are recorded below.

## Source findings and corrections

1. **Action listeners over-cancelled native events in c0.** At `lib/htmx/runtime.lykn:812`, c0 called `preventDefault` whenever an action existed. Upstream `processVerbs` routes ordinary actions through `addTriggerHandler` and `addEventListener` without `explicitCancel`; cancellation follows `shouldCancel(evt, eltToListenOn)` only. This matters for the shared `regressions.js:274` case, where a body-bound click action must leave the date input’s default unprevented. Candidate 185c removes the action-forced cancellation and retains `is-native-cancel` on the actual listened-on target.

2. **Naked empty trigger attributes were skipped in c0.** At `runtime.lykn:954`, c0 gated naked-trigger installation on a truthy attribute value. Upstream `initNode` tests `hasAttribute(elt, 'hx-trigger')`; a present empty attribute still selects the element-kind default trigger. Candidate 185c uses alias-aware attribute presence for the activation gate, while the parser retains default-trigger fallback for an empty value.

3. **Submit-control tracking used value truthiness in c0.** At `runtime.lykn:960`, c0 checked `element:getAttribute "form"` as a truthy value. Upstream `initNode` requires raw `type="submit"` plus `hasAttribute(elt, 'form')`, preserving attribute presence even for an empty value and the helper’s `data-` alias behavior. Candidate 185c switches this guard to `has-attribute`.

These were source-grounded review findings, not findings from mocked or upstream Sinon execution. The candidate correction delta is limited to the runtime cancellation and presence guards plus the fixture files. I made no product-source edits.

## Independent package proof on 185c

I archived exact commit 185c into `/private/tmp/p09-s04-review-185.vyqpoY`, separate from the active source worktree. The Rust CLI was built offline from the c0 archive with locked workspace dependencies; the Rust/compiler source paths are unchanged from c0 to 185c. Using that CLI against the 185c archive:

- `lykn build` exited 0 and built `@lykn/lang`, `@lykn/browser`, `@lykn/testing`, and `@lykn/htmx`.
- `lykn dist` exited 0 and staged the same four packages.
- Generated `htmx/deno.json` retained the package name `@lykn/htmx` and export `./mod.js`. The staged `package.json` export also points `.` to `./mod.js`.
- I placed the staged htmx package in a fresh Deno workspace and compiled a Lykn consumer importing `@lykn/htmx` by its package name, with no import map or direct `mod.js` remap. Pinned Deno 2.9.6 (`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`) reported two local dependency modules (`consumer → htmx/mod.js → htmx/runtime.js`); running the consumer exited 0 and printed `generated-manifest-consumer:pass`.
- The no-import Lykn control’s `deno info` graph reported zero dependencies.
- A browser IIFE built from the staged `htmx/browser.js` with `deno bundle --no-config --no-remote --format iife --platform browser` exited 0 and bundled two modules.

The independently staged 185c output hashes match the exact bytes recorded in the root receipt: runtime `e61a3a01af5e363fb5905d2047364fe96751e23fd28cd2c934867af5b4955b8d`, mod `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`, browser adapter `8f47d7550563c99074b3b453f115ade1476d237b8987754c6d73282084b9457b`, generated `deno.json` `a0413699d832483f816a3281d929978e9a76807b35fe4280643b5fd4a4d98e63`, and IIFE `39912d0d3d46a84deaf998278adeb2753823f36daf21880cecfb1f4f027668ff`.

The package consumer, graph and IIFE checks establish packaging and module resolution for this exact staged snapshot. They do not establish DOM behavior or any TR row.

## Root-owned native and gate evidence

The root-owned, exact-185c record is [root-ui-receipts.md](root-ui-receipts.md). It reports one native Run click followed by eight compiled-Lykn programmatic DOM actions per upstream/ESM/classic transport, with four independent HTTP counts `1/1/2/2` for default, once, multiple-event and changed-value cases; the intended result DOM regions updated. Root also reports the exact 185c `make check` exit 0 with 1,662 tests, 76 steps and 482 documentation tests. I retain that evidence with root attribution; I did not rerun the Make gate or perform those browser actions.

This smoke is narrow. It does not prove the 45 ordinary declarations or 15 shared records as a whole, nor native default cancellation, native form submission, submitter focus/click/path overrides, all filters/from/target/consume combinations, every cleanup/reprocess condition, or the assertion-level behaviors of the other cases. S08 boost behavior, S11 timed/viewport delivery, S06 queue behavior and S09 private/public API calls keep their recorded owners. The 45+15 map and all required case-specific assertions remain open for the final row walk.

## Current reviewer status

- TR-01 through TR-06: **open**; no row accepted by this report.
- Independently reproduced: exact-185c `build`, `dist`, generated-manifest Deno consumer, no-import graph and staged-browser IIFE.
- Attributed to root: preliminary exact-185c Make gate and the three-transport smoke in `root-ui-receipts.md`.
- Not established here: full 45+15 assertion reconciliation, native/default/form/submitter matrix, final TR criteria satisfaction, or final slice acceptance.

## c0 precursor package proof (superseded by the exact-185c proof above)

For completeness, I independently archived c0 into `/private/tmp/p09-s04-review-c0.UXQTuM` and ran the same real CLI, generated-manifest workspace consumer, no-import graph, and Deno IIFE checks before the c0 source corrections were committed. `lykn build` and `lykn dist` exited 0. Pinned Deno 2.9.6 resolved the bare `@lykn/htmx` package import to the staged manifest entry (`mod.js` then `runtime.js`), the Lykn consumer printed `generated-manifest-consumer:pass`, and the no-import control reported zero dependencies. The staged c0 runtime SHA-256 was `0e1386f006fa520977623a53396dd760c92f50451250dab1a8f8b3d6d874b0df`; its mod, browser adapter and generated deno.json hashes were `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`, `8f47d7550563c99074b3b453f115ade1476d237b8987754c6d73282084b9457b`, and `a0413699d832483f816a3281d929978e9a76807b35fe4280643b5fd4a4d98e63`. My staged-browser IIFE output bundled two modules at 81.59KB with SHA-256 `4685ababdeeee3a4a0b22f739c7f5453461f372d503d857c84061a50e7a8d469`. These outputs are retained as the distinct pre-correction package observation; the exact-185c results above are the applicable package proof for the current scoped candidate.

## Interim source and native evidence update (through 4e5dee9)

The report's 185c package proof above remains the latest independent build/dist,
generated-manifest consumer, no-import graph, and IIFE reproduction. It is
historical package evidence for 185c; it does not establish package or gate
behavior for later runtime commit `4e5dee9c4c78dfa5f0a6136670dc9a52b289adc5`.
That immutable source snapshot changes only `lib/htmx/runtime.lykn` relative to
`2597874f6401cedc2cf0915abe13f07e0470ce22`; its runtime SHA-256 is
`2b013a90f87481528c3413e5026548ce05613133282e156c29cc8cca31fa9641`.

### Cache/filter fixture discrepancy and corrected root receipt

Root's receipt records the actual `2597874f` upstream/ESM/IIFE comparison:
40 checks per mode, 51 real receiver keys, 45 actual GETs total, matching counts,
and upstream's actual filter TypeError/SyntaxError behavior. Seven original
expectations failed. Two were shared fixture-oracle/timing issues, not established
product discrepancies: both unknown-option checks expected `once`, while each
mode observed a single U+0020-space token; cache listener identity was checked
by immediately reprocessing after request dispatch had synchronously changed the
owner's class. The pinned upstream source shifts the next token before
whitespace consumption, and includes nonempty class in its attribute hash.

Root's later actual comparison uses fixture-only correction
`61940541b9570174d9f0628af09dcdf2ef1e2e3f`, with the actual staged runtime,
IIFE, and upstream hashes unchanged from the 259 group. Root reports three modes,
50/50 assertions each (150 total), 57 independently read receiver keys, and 48
actual GETs with matching mode/run/case/path and expected headers. The corrected
unknown-option receipt separately proves event count, owner identity, exact
`htmx:syntax:error` field, and one U+0020-space token. Cache array/spec identity,
caller-mutated spec, and listener lifecycle now pass the idle unchanged,
changed-attribute replacement, and subsequent stable reprocess controls. The
explicit `event.foo=false` / `window.foo=true` case requests once; with both
false it requests zero, distinguishing the upstream truthy fallback.

These are root-attributed native/browser and HTTP observations, not independently
replayed by this reviewer. The primary receipt is
[root-ui-receipts.md](root-ui-receipts.md), SHA-256
`0d0a4daf794980e5bbe97f5e0ddd564c5e38f8ccbcaa57b5dd40d7c2a6ee4e2d` at review
time. Its preceding 259 expectations and failures remain preserved; the 619
correction does not erase them. This bounded group does not close the full filter,
cache, changed/from/once or native activation obligations.

### Submitter route/value source review at 4e5dee9

I compared the immutable 4e5dee9 runtime change with pinned upstream
`src/htmx.js` `issueAjaxRequest` 4319–4365 and `getInputValues` 3656–3707. The
change preserves the initially tracked button for raw `formaction` and
`formmethod` routing before value collection clears a detached tracked field.
Value selection then uses a still-connected tracked button, or the request owner
only for a BUTTON or raw INPUT `type="submit"`; it no longer guesses from
`event.target` or the event type. Empty raw route attributes and invalid raw
methods retain the upstream branches. Existing FormData collection and GET
same-name delete/append behavior are unchanged in this diff. This is a source
review only: it does not prove native POST/GET wire order, detached submitter
behavior, form controls, or full TR-05, all of which remain open.

### Ordinary listener source review and API boundary

I compared 4e5dee9 listener/state code with the assigned upstream ordinary
`from`, `target`, `consume`, `changed`, `once`, and disinherit test bodies. For
normal dispatched DOM events, the order matches the source: owner connectedness,
native cancellation on the listened-on target, filter, event metadata/dedup,
consume, target, once, changed, then trigger/action. Changed state remains keyed
by spec and listened-on target; once state remains node-level. From-listener
ownership and cleanup records preserve the actual target/listener pair. This is
source review, not native TR-03/04 acceptance; selector behavior remains tied to
the prior S02 evidence and lifecycle/default-action witnesses remain outstanding.

One exact but unexecuted direct-call edge remains explicit for the S09 API
owner: upstream only applies a target modifier when `evt.target` is truthy;
4e5dee9 rejects when a specified target receives an event with a null target.
Normal native dispatch into the installed listeners supplies a target, so this
difference is not a blocker or a discrepancy in the assigned native bodies. No
waiver is implied for any actual public/private direct-listener caller if later
executed.

## Status at the 4e5dee9 interim review

- TR-01 through TR-06 remain **open**; this report accepts no S04 row.
- Root-attributed 619 browser evidence is bounded to its recorded cache/filter
  and truthy-fallback controls. The 259 fixture failures remain part of history.
- The 4e5dee9 submitter correction has source-review support only; native wire
  evidence for TR-05 is pending.
- Exact current 4e5dee9 package reproduction, final no-dist suite, canonical
  Make gate, full native matrix, full assertion walk, and final slice acceptance
  remain owed. Do not carry forward the 185c package proof without an explicit
  exact-input applicability check.

## Review-process provenance

During this report update, an attempted Python wording-helper command was rejected
by auto-review before execution; no Python ran. A direct `sed` replacement then
completed the two textual corrections. A malformed commit command was also
rejected before execution and created no commit. The report was first committed
locally as `8ac46e6a911edf26fde2aec5b947ee7bb76f839a`, then amended with
`git commit --amend --only` on this report path to produce
`2ab4edca6b86ffc1f1d4dfe2f5bb510a779b7ec9` with contiguous required trailers.
CDC preserved the predecessor under
`refs/codex/recovery/project09-s04-review-8ac46e6a`. The amended commit's parent
was `3acae9208c5f2d8db1d907a47641793871735ff6`; the current worktree had advanced
past that commit before this note. This provenance records the local history
correction only; it does not alter the review or acceptance status.

## Bounded evidence crosswalk after 5d79

This crosswalk reconciles CC's committed semantic 45+15 map at planning
`cefea8ed2697c7bb57218214861f447eb4df5c95` with root's exact-5d79 primary
receipt (working-file SHA-256 `da73898a74ca709fdf38f7dda189e1c2bc27dfcb6c2138bcbb6a78766954298e`).
Root's upstream/ESM/classic runs passed 102/102 observations per mode for this
fixture group. These rows identify bounded coverage and remaining assertions;
they do not accept any TR ledger row.

| Source record(s) | Bounded observed evidence | Remaining distinction / owner |
|---|---|---|
| `hx-trigger.js:20` | Root observed the `changed` owner counts `0→1→2→2`. | The fixture uses `hx-trigger="input changed"` and dispatches `input`; the source body uses `click changed` and `.click()`. Treat the observed value-history result as useful changed behavior, not exact source-body execution; retain an exact click-shaped witness or explicit partial mapping. `:43/68/111/154` changed-from, separate target histories, and per-owner/spec cases remain to be executed. |
| `hx-trigger.js:196` | Repeated native/programmatic clicks on the `click once` owner left its route count at one. | This is bounded support for the base once body. The separate two-once-spec / second-owner controls test node-level state and ownership, not the line-219 body. |
| `hx-trigger.js:219` | The fixture’s `multi` route received two events. | The source body is `click once, foo`, then the separate `foo` action via `htmx.trigger(input, 'foo')`. Current fixture uses `click, arc03:probe` without `once`. This does not execute the assigned body or its public API call; keep the exact API invocation with S09 unless actually exercised. |
| `hx-trigger.js:1183` | The 5d79 fixture uses the source-shaped form click and live `classList.contains('bar')` filter; root observed its real request. | This exact body is covered in the bounded 5d79 receipt. |
| `hx-trigger.js:540` | The 439 native packet observed one external button event reaching a DIV owner, with the expected empty request body. | This is one positive simple-`from` witness. The full from population and cleanup/order cases remain: `557/570/583/596/610/624/638`, `652/684/701/1196`. S02 selector-helper evidence does not execute these S04 listeners. |
| `hx-trigger.js:368/721/1225` and `755` | No matching 5d79 native result is attributed in the primary receipt. | Dynamic conditional target class, body/owner/competitor target rejection plus matching target, CSS target competitor, and nested consume propagation remain open. |
| `hx-trigger.js:11/262/319/325` | Current focus request uses an explicit submit trigger. | It does not exercise form click, `data-hx-*` activation aliases, or default form-submit/input-change triggers. Direct parser-array calls in `319/325` remain S09 when not invoked. |
| `parameters.js:127/173` | Root observed trusted focusin/focusout, actual `requestSubmit()` calls with `SubmitEvent.submitter === null`, a focused button value on the first wire, and no submitter value after focusout. | This is an actual DOM/HTTP adaptation, not a private `getInputValues` invocation. `parameters.js:144/161/185` (submit input, inside-form focusout, nested descendant click) remain distinct; exact private method calls remain their assigned API owner. |
| `regressions.js:274/324/345/366/388/410/432/454/475` | Not covered by the 5d79 focus receipt or 439 submitter route/value group. | Native date-input default, nested link/button/form prevention, external listened-on controls, and removed-button miss still require their source-specific actual default-action observations. |
| `hx-disinherit.js:84` | S02 owns the earlier disinherit policy witnesses; its closing record explicitly carries this parent-keyup/child-click body to S04. | The exact two-event topology and isolated snowflake text remains S04 composition evidence; do not inherit it from the first five S02 disinherit declarations. |
| `hx-trigger.js:286/319/325/1290/1322` and direct trigger helpers | 619 provides bounded public-cache shape/identity/mutation observations; the runner dispatches actual DOM Events in several cases. | Exact private `getTriggerSpecs` calls/arrays and original `htmx.trigger`/`htmx.on`/`htmx.off` invocations remain S09 when not executed. Underlying runtime behavior is not a pass of those method-specific calls. |

The 439 route/value packet and 5d79 focus packet are source/output-specific,
root-attributed receipts. The 4e5 product runtime is unchanged through 5d79;
this supports retaining the 439 runtime observations where the primary receipt
names that exact runtime input. It does not fill the native default-action,
from/target/consume, cleanup, or full shared-activation gaps listed above. The
complete 45+15 assertion map, current exact package and final gates remain open;
TR-01 through TR-06 remain **open**.

## Bounded evidence crosswalk after 259162

This update reconciles the current source-body map with root's exact-259162
receipt, primary-file SHA-256
`bfc2227f59308617c5620c6802d62feb75054bceb5d85aaab97ad2e5a38ac51e`. The
candidate preserves the 4e5 runtime, so the 259162 fixture-only changes do not
invalidate the named 4e5 runtime observations. Root reports 151/151 observations
per upstream, ESM, and classic mode (453 total), 117 independently checked
receiver keys, and 114 actual HTTP requests across modes. The packet is strong
bounded native/HTTP evidence; its counts do not turn every original assertion
in a source body into a pass.

| Source record(s) | Bounded evidence now present | Remaining assertion or owner |
|---|---|---|
| `hx-trigger.js:20` | The added `changed-click` case now uses `click changed` and native clicks; checkpoints are `0, 0, 1, 1`. | This is the source-shaped click/value-history witness. The older `input changed` case is supplemental, not a substitute for this result. Other changed histories at `43/68/111/154` remain distinct. |
| `hx-trigger.js:196/219` | Once suppresses repeated clicks; `click once, foo` yields counts `1, 1, 1, 1, 2` after actual click attempts and a real `foo` event. | The source's `htmx.trigger(input, 'foo')` call is not executed by the fixture; retain that method-specific API invocation with S09. Do not claim the direct API assertion from an equivalent DOM event. |
| `hx-trigger.js:286/1290/1322` | The preceding 619 group has actual cache identity/mutation and selected parser-shape observations; 259's additional controls do not enumerate every parser example and every expected cache entry/field vector. | Full `286` example vectors and `1290` cache examples/count remain pending TR-01. Exact raw-spec array reuse and mutated contents at `1322` have bounded evidence, but direct `getTriggerSpecs` calls/returned arrays remain S09 unless actually invoked. |
| `hx-trigger.js:540/557/570/583/596/610/624/638` | Root observed one request for body, document, window, closest, find, next, previous, and shadow-root consumers. | These are real listener routes, but the closest/find/next/previous fixture selectors and event shapes are not all identical to their bodies. The external `from:#selector` record at `540` and any source-specific selector/body assertions not named in the packet remain separately mapped; do not infer them from the aggregate “from” label. |
| `hx-trigger.js:652` | A real outerHTML swap removed `listenerInfos` from the canonical old record before a later body event; the removed owner stayed at one request. | This is direct bounded cleanup evidence for the recorded swap path, not every reprocess/detachment lifecycle. |
| `hx-trigger.js:684/701/1196` | The two mixed external targets at `701` produced two serialized requests; body/document/window and extended-selector routes were exercised. | `684`'s owner-local plus external-spec pairing and `1196`'s paired CSS descendant selectors are not established by the two external-target count. Keep those exact topology/selector assertions open unless the receipt names them. |
| `hx-trigger.js:721/755/1225` | The rejected target showed `consume` stopping propagation before an ancestor observation/request; the accepted target sent one request. | This does not execute the full body/owner/wrong-target matrix at `721`, the nested parent-action/request-and-swap assertions at `755`, or the paired descendant CSS competitor at `1225`. Preserve those body-level gaps. |
| `parameters.js:127/173/185` | The earlier focus receipt covers trusted focus tracking and outside-form clearing; 259 adds a real nested-submit click whose trusted event has the same submitter, is prevented, and sends `nestedSubmit=nestedValue`. | This is native evidence for the nested-descendant submitter value path in `185`, not a private `getInputValues` call. `144` (submit input) and `161` (focusout to another control inside the form) remain distinct; the private method call remains S09. |
| `regressions.js:274/324/345/366/388/410/432/454/475` | The 259 packet exercises nested submit and some real listener routes, but does not report the source-specific native default-action outcomes for this regression set. | Keep date-input default, nested link/button/form prevention, external listened-on controls and removed-button miss open until their actual default-action/result assertions are observed. Submit-event `defaultPrevented` alone does not prove click-event cancellation. |
| `hx-disinherit.js:84` | The 259 receipt does not add the exact parent-keyup/child-click plus isolated-snowflake topology. | Retain as S04 composition with S02; earlier S02 disinherit cases do not cover this record. |
| `hx-trigger.js:1115/1130/1183`, other filter records | Prior 5d79/619 evidence remains available for its named action, naked-trigger, this/class and filter/cache assertions. | Keep each unobserved source assertion and its original event/API call distinct; the 259 route and count totals do not expand those proofs. Exact direct `htmx.trigger`, `htmx.on/off`, and private parser calls remain S09 when not executed. |

The source-specific additions in this packet close the earlier mapping concern
for the `click changed` body and materially strengthen real from routing,
cleanup, consume, and nested submission. They do not close TR-01 through TR-06
or the 45+15 assertion map. Current package/gate evidence and the final native
matrix remain separately owed; no result here upgrades an entire declaration
or source test body to passed.

Commit `8835987b92e093a11ed51c7abd1c555488f79c38` contains this crosswalk but
its final Billo co-author trailer is missing the closing angle bracket. I
preserve that commit and correct the trailer provenance with this follow-up
report commit; no source or evidence content is changed by the correction.

## Exact beeb8 package reproduction and current gap walk

I archived exact source commit beeb8a6ae7f3dbefefee8c2d9ed1a2450afb9288 to
/private/tmp/p09-s04-review-beeb8.9jf9PI. The source delta from accepted
fixture predecessor 7ae800331952983f2668ae471eb51f2e146f33f3 is limited to
examples/htmx/arc03-trigger/{cases,runner,server}.lykn; the product runtime
is unchanged at source SHA-256
2b013a90f87481528c3413e5026548ce05613133282e156c29cc8cca31fa9641.

Using audited CLI binary
419ea3e2801ba68da853f63bc0b4b2095250d4a44be999afa6e6c30b4d656034,
lykn build and lykn dist both exited 0. The fresh Deno workspace included the
staged htmx directory unchanged as a member with generated name @lykn/htmx and
export ./mod.js; no import map or direct-file alias was used. Pinned Deno 2.9.6
(b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71) reported
the bare-name Lykn consumer graph as consumer → staged htmx/mod.js →
htmx/runtime.js (two local dependency modules), and check/run passed with
generated-manifest-consumer:pass. The separate no-import Lykn consumer had
zero dependencies in deno info, checked, and ran with no-import:pass.

The staged browser entry bundled successfully with the real cached esbuild
through Deno (deno bundle --no-config --no-remote --format iife --platform
browser): two modules, 81.74KB. Deno emitted its experimental-bundle warning;
the command exited 0. Independently staged output hashes were runtime
4aade131a8e0ea95fbf310abf88f21ceebb569ca02e36ff746767187306f668c, mod
89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc, browser
adapter 8f47d7550563c99074b3b453f115ade1476d237b8987754c6d73282084b9457b,
generated deno.json a0413699d832483f816a3281d929978e9a76807b35fe4280643b5fd4a4d98e63,
and IIFE 34450eebf97648ca7179bc0a9c2d3c8da2036049bfdf01e7d5deb6f9453cd14f.
The runtime, mod, adapter, and IIFE hashes match the exact-beeb8 served assets
in root's primary receipt; the manifest is the package's generated manifest.
I inspected the staged file list: it contains the htmx module/runtime/browser,
their declarations, package manifests, README, license and build stamp, with
no Arc03 runner/cases/server files. The declaration files are re-export stubs;
they do not add runtime or fixture behavior. This proves package staging,
manifest resolution, the zero-import control and IIFE bundling for exact beeb8;
it is not DOM parity or a TR-row acceptance.

Root's current primary receipt separately reports the exact-beeb8 native
default-trigger group: all 188/188 scoped observations per upstream, ESM and
classic mode; 141 real HTTP requests across modes; trusted input edit with zero
request before blur and the default-input POST; native default-form submit;
and the explicit data-hx-* form click. This is root-attributed browser/wire
evidence, not my reproduction. It supports the bounded source bodies
hx-trigger.js:262/319/325; it does not cover the remaining source bodies or
the separate native cancellation regression family.

### Remaining discriminators

This is a readiness crosswalk, not a final source-body pass list. The precise
unexecuted distinctions after the named receipts are:

- TR-01 parser/cache vectors: retain every 286 example vector and the exact
  1290 thirteen nonempty cache-key examples, entry count and fields. Upstream
  does not cache raw empty ''; raw whitespace '  ' caches an empty array,
  with default click supplied separately by trigger setup. A real initialized
  listener plus a real click and its canonical triggerSpec can observe fallback
  behavior without calling private getTriggerSpecs. The earlier 619 cache
  identity/mutation observations do not enumerate these vectors. The literal
  private getter/returned-array API checks remain S09.
- TR-04 changed histories: hx-trigger.js:43/68/111/154 still need independent
  intermediate counts for from-input target value history, two event targets,
  two owners, and two distinct from specs. The exact :20 click-changed witness
  and 5d79 focus/once receipts do not imply these four arrangements.
- TR-04 selectors and target: :540 needs the source external from selector
  behavior if no exact receipt is attributed; :721 needs body, owner, wrong
  child and matching child outcomes; :1196 needs both actual descendant-CSS
  from selectors and resulting owner swaps; :1225 needs the competing
  descendant target and matching target. :368 dynamic target-class remains
  distinct from :1183 this.classList. The 259 target/consume count does not
  fill those body assertions.
- TR-04 lifecycle and consume: exact :652 recovery passed in all three modes
  on 7ae, including real manual hold/release and final child2/parent1 counts.
  The :684 local-plus-external pairing is also in 7ae. For :755, the current
  runner proves child1 request, no parent request after the consumed click,
  and a later live parent click; it does not record the original body's
  child-still-parent relationship or child response text assertion
  (parentElement identity and bar text). Keep that source body bounded/partial
  unless those two scalars are recorded.
- TR-05 shared parameters: beeb8's new input/default cases do not prove
  parameters.js:144 (focused submit INPUT name/value) or :161 (focusout to
  another control still inside the form). Actual :127/:173 focused-button
  and outside-form-clear evidence and 7ae's nested descendant submit wire at
  :185 remain bounded to their own controls. Private getInputValues calls
  remain S09.
- TR-05 shared native cancellation: the beeb8 receipt does not cover
  regressions.js:274/324/345/366/388/410/432/454. Keep date-input
  defaultPrevented=false separate from nested link/button, nested form-button,
  and external form/button/link defaultPrevented=true outcomes. Observe the
  actual dispatched event after the product listener; a prevented SubmitEvent
  does not establish click-event cancellation. :475 remains its own
  removed-button-during-click no-exception miss. Literal public htmx.on stays
  S09 when not run.
- TR-04 shared inheritance: hx-disinherit.js:84 still requires the exact
  parent-keyup/child-click pairing and isolated snowflake text; prior S02 and
  current route evidence do not establish this composition case.
- S09 method boundary: direct private getTriggerSpecs and getInputValues,
  plus method-specific public htmx.trigger/on/off, remain with their method
  owner whenever the original calls were not executed. Equivalent native or
  CustomEvent dispatch proves event behavior only.

TR-01 through TR-06 remain open. The exact-beeb8 package reproduction and
root's bounded default-trigger receipt do not establish full 45+15 assertion
closure or final slice acceptance; root's final no-dist/Make gates and the
remaining native and source-body assertions are still required.

## Evidence update through the 98d2 fixture stop

Root's current primary file is
[root-ui-receipts.md](root-ui-receipts.md), SHA-256
73c7a2dc8ae7759f17b524cfe17387cb6290143ff609b10a6eb29e957a87b859. The
following exact-source receipts supersede the corresponding “remaining”
entries above without changing the row dispositions:

- Root reports exact 620b native cancellation across upstream, ESM and classic:
  43/43 executed observations per mode. The actual date click remained
  defaultPrevented=false; the nested link/button and external form/button/link
  events had their source-specific true values. This supersedes the earlier
  beeb8-era cancellation gap.
- Root reports the exact 5b116 parser/cache group at 63/63 per mode. It
  exercised all 22 parser vectors through real initialization and public
  raw-string cache contents, the 21 applicable listener arrays, and the
  separately reset 13-literal cache with exactly 13 keys. Empty raw attribute
  and whitespace raw attribute remain distinct: empty does not create a cache
  entry, whitespace caches an empty array, and the actual initialized listener
  separately uses the default click trigger. This supersedes the earlier
  pending-vector entry for TR-01. Direct private getter/returned-array calls
  remain S09.
- Root's ab096 native-regression receipt covers the focused submit INPUT,
  same-form focusout and button-removal cases. The first actual POST included
  s1=bar; after trusted focusout the next body omitted s1. The removed-button
  click remained disconnected through form bubbling with no submit, error or
  request. These are bounded public activation/wire results; private
  getInputValues calls remain S09.
- Exact 98d2 imports run-changed-dom from runner.js in both ESM and classic
  drivers, while its runner export form lists run, run-native-regressions,
  run-native-cancellations and run-parser-cache-vectors, but not
  run-changed-dom. This is an actual named-module wiring mismatch in the
  fixture. Root's exact native attempt was one upstream Run click on
  assertion-changed-20; it stayed Ready without a receipt through the
  11-second UI deadline. No changed-history programmatic action ran, no other
  mode/case was clicked, and all 15 mode-qualified receiver keys were
  independently zero with null request. The root receipt records the emitted
  runner's missing export. This is a failed fixture initialization, not
  changed-value behavior evidence or a product discrepancy.

The beeb8 package proof remains applicable to the production package inputs:
the exact beeb8-to-98d2 diff names only the five examples/htmx/arc03-trigger
fixture files. Runtime, module, browser adapter and package manifest sources
are unchanged, and root's 98d2 receipt says served runtime, IIFE and upstream
bytes stayed byte-identical. I did not rerun build/dist for 98d2; the
independent beeb8 generated-manifest consumer, no-import graph and IIFE proof
apply only to those identical package inputs and do not prove the failed
fixture can initialize.

### Remaining evidence and source-body limits at this checkpoint

- TR-01's runtime parser/cache vectors are now root-observed for 5b116; the
  private getTriggerSpecs API remains S09.
- The changed-history records 43/68/111/154 have no browser result from 98d2:
  the root attempt stopped before any changed stimuli. Their per-target,
  per-owner and per-spec intermediate counts and DOM checkpoints remain open.
- The filter bodies at hx-trigger.js:333/344/356/414/435/501/1183 have prior
  request-count evidence, but the runner lacks actual owner DOM checkpoints.
  For the same-Event false-then-true compound and global-function/property
  cases, it also lacks an intermediate zero-request/unchanged-text read before
  mutating the Event or global. A first erroneous request followed by
  handledFor dedup could otherwise still produce terminal count one. Add or
  retain source-specific negative text and positive response-marker assertions
  before calling those bodies complete. The 1183 source body is especially
  clear: text remains Not Called after the first click, then changes after the
  class mutation and second click. Runtime/syntax error bodies assert error
  type/source, not response text; do not invent a text obligation for them.
- For ordinary from/target coverage, keep source-shape distinctions: line 540
  needs the external selector and owner-click-zero control; next/previous
  bodies at 624/638 are selectorless while the current routes use explicit
  button selectors; 596/610 selector and target DOM outcomes need their
  source-shaped assertion; 721 requires all rejected and accepted event
  targets; 1196/1225 require their CSS descendant selector competitors.
  Counts alone do not prove those response-target text outcomes.
- The 7ae line-652 recovery and line-684 request pair remain real bounded
  observations. CDC's current source-map review distinguishes line 684's
  first DOM settlement from its final response text, and line 701's two
  extended-selector requests from the final response marker. For line 755,
  the current fixture has child count one, parent zero after consumption, and
  a later live parent request, but does not record the original child-parent
  identity and child response text assertions.
- The earlier report phrase “parent-keyup/child-click pairing” for
  hx-disinherit.js:84 was imprecise. The exact source declares parent
  hx-trigger=keyup but dispatches only child.click(); it asserts the child's
  firstChild target/text and that the isolated parent innerHTML contains two
  snowflake matches. Parent keyup is topology/context, not a required second
  action.
- Root's 620b and ab096 receipts now cover the native cancellation family,
  parameters.js:144/161 and regressions.js:475 at their observed browser/wire
  scope. Their direct private/public method calls remain with S09 where the
  source uses those methods. The remaining assigned records keep their
  original per-body distinctions.

The exact 98d2 failure reached the adopted five-iteration cap. No source fix,
extra correction iteration or subsequent group is authorized without the
Operator decision recorded by CDC. All TR-01 through TR-06 remain open; the
changed-history receipt, affected source-body assertions and final no-dist/
Make acceptance remain outstanding.

### Exact source wiring and bounded stop

At immutable source 98d2bfd7e5faa1e69c1b6c8920942260f83a88c7, both
driver-esm.lykn and driver-global.lykn import run-changed-dom from runner.js.
The runner's export form provides run, run-native-regressions,
run-native-cancellations and run-parser-cache-vectors, but omits
run-changed-dom. This directly explains the named-module import failure. Root
also records that the emitted runner export list omitted runChangedDom. This is
a fixture module-linkage failure, not a runtime behavior result.

Root's exact-98d2 native attempt was one upstream Run click on
assertion-changed-20. The page stayed Ready without a receipt through the
11-second UI deadline. No programmatic changed stimulus ran, ESM/classic were
not clicked, and all 15 independent mode-qualified receiver reads stayed
count zero with null request. The primary receipt preserves the exact served
runner/cases hashes and the attempt.

I verified package-proof applicability by the exact commit diff: beeb8 to 98d2
changes only the five examples/htmx/arc03-trigger fixture files. Production
runtime, mod, browser adapter and package manifests are unchanged; root's
receipt also reports byte-identical served runtime, IIFE and upstream. I did
not rebuild/dist exact 98d2. The independent beeb8 package, manifest consumer,
zero-import graph and IIFE proof therefore remain evidence for the identical
production package inputs, but do not validate runner linkage or permit
changed-history claims.

### Source-map status superseding the beeb8 gaps

The exact 5b116 root receipt supersedes the earlier pending TR-01 parser/cache
vector entry: all 22 parser vectors and the 13 nonempty raw cache keys/fields
were observed through actual initialization and public cache values, with 63
checks per mode. Empty raw input, whitespace raw input, and actual default
click activation remain separately described above. Exact private getter calls
still belong to S09.

The exact 620b receipt supersedes the beeb8 native-cancellation gap with
source-specific date, nested link/button, and external listened-on control
results across all three modes. The ab096 receipt likewise supersedes the
earlier open status for parameters.js:144/161 and regressions.js:475 at the
observed native focus/wire/removal scope. Direct private getInputValues calls
remain S09.

At this stop, the changed-history cases 43/68/111/154 have no native or
programmatic result: the only 98d2 Run attempt failed before module
initialization. The prior source-body gaps also remain where no later exact
receipt names the missing assertion: filter-owner unchanged/updated DOM,
same-Event intermediate rejection in compound/global filters, from 540
negative and response target, selectorless next/previous and their target DOM,
target 721's complete rejected/accepted matrix, descendant selectors 1196 and
1225, and the child relationship/content assertions for 755. The 652 and 684
requests/swap observations are bounded; the receipts do not establish every
source-specific final DOM assertion for those cases, which remain open unless
a later exact receipt records them.

For hx-disinherit.js:84, the earlier “parent-keyup/child-click pairing”
wording was imprecise. The parent declares hx-trigger=keyup, but the original
body performs only child.click(). Its assertions check the child's
firstChild target/text and then require exactly two snowflake matches in the
isolated parent's innerHTML. The parent keyup declaration is topology/context,
not an additional required event.

All six TR rows remain open. The correction cap is exhausted at the 98d2
fixture stop; this report records no authority for a source fix, another
iteration, or a later group. Final source-body closure remains outstanding.

### Root's exact-98d2 gate and linkage follow-up

Root subsequently appended an independent linkage/gate section to the primary
receipt; the reviewed file snapshot SHA-256 is
89382b05ced00306c6029a28a7d76b33b902f0a86d7285f1a9b43c2d99d6fe1c. On exact
98d2 with no staged dist present, standalone make test-suite passed 1,662
tests/76 steps, and make check passed build/lint, the same 1,662/76, and 482
documentation tests; both exited 0 and left the checkout clean. These exact
candidate gates passed, superseding the earlier “gates outstanding” status for
98d2. They do not compensate for the changed driver module-linkage failure:
the actual HTTP driver bundle with its complete served import graph failed
with the missing named runChangedDom export. No changed-history behavior was
executed, and the five-iteration cap still prohibits another implementation
attempt without the Operator decision.

### Iteration06: repaired linkage and final changed-history replay

The Operator approved one fixture-only sixth correction for the missing
`runChangedDom` export, complete HTTP graph links and all 15 changed pages. At
frozen source `5eb2677ad25af4976ba4fd84e96dccc7bdd65e75`, the full diff from
98d2 is exactly one line in `examples/htmx/arc03-trigger/runner.lykn:2116`,
adding the already-defined `run-changed-dom` to the export form. No driver,
server, case body, runtime or package input changed. I independently checked
the frozen helper and all five source bodies (hx-trigger.js:20/43/68/111/154):
the checkpoints inspect synchronous configRequest counts, real HTTP counts and
target text; case111 records owner dispatch order separately from unordered
wire arrival. This source review found no additional body defect.

Root linked both actual served module graphs with pinned Deno and no
runner/cases externals: the global graph resolved three modules and ESM
resolved five, including the real package `mod.js` and `runtime.js`; both
exited 0. All 15 fresh receiver keys were independently zero before the runs.
Each of the 15 case×mode pages received one native Run click. Cases 20, 43, 68 and
154 completed in all three modes, for 12 clean pages. Case 111 was Failed in all
three modes at 34/37 checks. The actual denominator was 339 executed checks,
330 passed and nine failed; the prompt's forecast 342 used 38 checks for case 111,
while the emitted runner has 37. Root ran exact-candidate standalone
`make test-suite` and canonical `make check` from a clean detached checkout:
both exited 0 with 1,662 tests/76 steps, and make check also passed 482 docs.

The three exact case111 failures were the same in each mode:

- `TR01-changed-111-wire-owner-pair-first` projected only owner-a from its
  pre-release history snapshot.
- `TR01-changed-111-wire-owner-pair-final` projected owner-a, owner-b,
  owner-a from its second pre-release snapshot.
- `TR01-changed-111-final-pair-released` was false. Its composite also
  requires the earlier fourth-count wait to have observed four arrivals, so
  that result alone does not prove a failed manual release.

Other observations in the same case passed: synchronous configRequest owner
order was a,b then a,b,a,b; the target displayed `Requests: 1`, `Requests: 2`,
`Requests: 3` and `Requests: 4`; the first response-pair release composite
passed. After the page finished, direct receiver reads showed count4 in each
mode. Each final `/history` contained all four GETs with owner sequence
a,b,a,b, the expected target, empty request body and `holdRelease: manual` on
all four. Root retained the raw final history and count JSON under
`/private/tmp/lykn-p09-a03-gate.ssmkTR/p06-history-*-111.json` and
`p06-post-*-111.json`. The generated runner hash was
`a83789b45ab476f17df180a86c68364dadd84942a659ece2dc9d9713cf04a6b4`; I
verified the history projection reads the JSON `hxTrigger` field and checks
owner-array lengths and per-owner counts.

The two same-URL requests are held by the fixture before either response is
released. That ordering is consistent with the short pre-release histories
and later complete direct histories. Root records Chromium same-URL transport
serialization as a plausible but unconfirmed explanation; there was no
controlled transport comparison, so this is not a proven cause. Preserve all
three UI assertion failures as failed. The evidence shows both actual owners
eventually issued their requests and all held responses were manually
released, but the in-page grouped history observations did not pass. This
bounded fixture mismatch does not establish a core trigger behavior failure or
full source-case parity. The exact root packet snapshot reviewed for this
distinction is SHA-256
`19cfc93f2464c5d5843e0dba83621eafee833175e70164f983df9725a90553e7` in
`/private/tmp/lykn-p09-a03-gate.ssmkTR/s04-root-ui-receipts.md`; the canonical
root-owned artifact remains the authority for the final receipt.

Iteration06 exhausted the approved total budget of six. No source edit,
replay, corrected oracle or additional iteration is authorized by this
evidence. TR-01 through TR-06 remain open, and S11 remains gated on independent
full S04 acceptance. The full original45+15 assertion reconciliation and the
previously enumerated gaps remain binding; this bounded export repair and
changed-page run do not close the slice.

### Iteration07: upstream-only headers-first held-body trial

The Operator approved one native streaming-body variant, with upstream111 as
a hard first gate and no second transport design, repeat, or candidate-mode
run unless the required decision allows it. The approval and preserved prompt
are at `1453381127d3ca1ed95fb1e1283e08061dee35f3`. I inspected frozen source
`64fad26585cd05e5af600196081708890e6c62ef`, exactly two allowed fixture paths
over `5eb2677ad25af4976ba4fd84e96dccc7bdd65e75`. The runner keeps the 37
previous case111 assertions, stimuli, URLs, response strings, release order,
and wait bounds; it adds five observations. The server returns a real
no-store Response immediately with a native ReadableStream body. Manual and
timeout completion enqueue the exact encoded body and close once under a
completion guard; cancellation clears its timer and pending entry and records
`cancelled`. No product/runtime/package path changed.

The real manual warm-up captured HTTP 200, `Cache-Control: no-store`,
`Content-Type: text/html; charset=utf-8`, and chunked transfer headers while
the origin record remained pending and no body bytes were present. The exact
released body was `Requests: 1`, with final manual hold state. The inspected
files are `/private/tmp/lykn-p09-s04-iteration07/manual3.headers` (SHA-256
`34d7294b7faa032548fc327206e9d4c5a6cad8c3f8876dbf1cca75da83958203`) and
`manual3.body` (SHA-256
`14d43c8327730a359e529daf14bac54e844f3a2855893a60fec2327b489a3d6e`). The
separate real timeout warm-ups, including late release409, remain preserved
in CC's reproduction.

Root's primary receipt snapshot was SHA-256
`e0b7e804521e6d2e1f28c68c7527b86f2df2d870922f3f0b9792f1a84bd18262`. The
exact `64fad` standalone no-dist `make test-suite` passed 1,662 tests/76 steps,
and canonical `make check` passed build/lint, the same 1,662/76, and 482 docs;
both exited 0 on a clean detached checkout. The exact HTTP global and ESM
graphs linked with no externals, respectively three and five modules, against
fresh explicit-URL reloads. The first loopback-prefix reload reused the old
bundle and was discarded; the exact module-URL reload fetched the frozen
runner. The owned server was stopped after the trial.

On the fresh upstream page, one native Run and the unchanged eight authored
DOM clicks executed. All 37 pre-existing assertions passed. The two body-held
target observations and final four-response XHR completion/timing observation
also passed. The two new pre-release XHR-header snapshots failed:

| Added observation | XHR rows at checkpoint | Origin hold states | Result |
| --- | --- | --- | --- |
| `TR01-changed-111-headers-first-pair` | `[]` | `pending,pending` | Failed |
| `TR01-changed-111-headers-second-pair` | `[]` | `manual,manual,pending,pending` | Failed |

The page therefore reported 40/42, with two failed observations. Both same-URL
requests reached the real origin before either body was released in the first
pair; the second pair also had two real pending origin records after the first
pair's manual responses. The target stayed unchanged before each pair release.
The later XHR observer recorded all four status 200/no-store HTML/chunked
responses at readyState 2 and DONE at readyState 4, with measured state2-to-4
intervals 0.20, 0.30, 0.20 and 0.40 ms. Root independently read the final upstream
history: four expected owner IDs in a,b,a,b order, exact target, empty bodies,
and all four manual release states. The two failed pre-release snapshots
remain failed. Later state2 rows cannot be substituted for their earlier
checkpoints.

The manual curl warm-up proves the actual server emits headers before body;
the pending origin records prove the browser-triggered same-URL requests reach
the server before body release. The in-page XHR observations do not show a
readyState2 row at those pre-release snapshots. These facts distinguish
server-side headers/body behavior from the browser event observations. A
same-URL transport or event scheduling explanation remains unconfirmed; there
was no controlled transport comparison, and this report does not attribute a
cause to Chromium or to htmx. The two new XHR observations were explicitly
additive metadata checks, but the page's `Failed 40/42` result stands under the
current oracle.

The ESM and classic browser keys remained count0 with null requests; root
stopped after the required upstream-first gate failed. The server cancellation
callback's cleanup/`cancelled` state is verified by source inspection only; no
browser body-cancellation outcome was observed.

If the Operator wants to continue using the same frozen bytes, the narrow
decision option is to explicitly classify only these two early-XHR-exposure
observations as diagnostic, preserving their failed values and retaining the
37 existing checks, both pending/body-held checkpoints, curl headers-before-
body evidence, and final request/release assertions as required. Without that
explicit scope decision, the issued upstream-first gate has failed and root
must stop here; no ESM/classic replay, new variant, source edit or rerun is
authorized by this report. Even with a scope decision, all remaining original
S04 witnesses and independent full TR-01 through TR-06 acceptance remain
required. Timed S11 stays gated on full S04 acceptance.

### Approved same-byte ESM/classic replay and semantic completion review

The Operator approved keeping the two early-XHR observations as failed
diagnostics while requiring all 37 original assertions plus the held-body,
origin, release and final-completion behavior. The decision is recorded in
planning `66e659156d5b0d1f8103b44a34425b45ab539fe0`. Root replayed ESM and
classic on the same clean source, generated modules and server bytes pinned at
`64fad26585cd05e5af600196081708890e6c62ef`. I independently checked the raw
four-request histories for both pages: each has GET owners a,b,a,b, the same
per-mode/case URL, exact target, empty request body and four manual releases.
The root receipt snapshot SHA-256 is
`2a7f3845297e5c67c6dfb92d24ce8e4e7b241d03a95ebab1352121d28f14183b`.

Each page used one native Run and eight authored DOM clicks. All 37 prior
assertions passed in both modes. The two held-body target checks passed, with
both origin requests pending before the first release, then the first pair
manual before the second pair; the second target checkpoint was
`Requests: 2`. Synchronous and wire owner sequences were a,b then a,b,a,b.
Both original manual-release composites passed, and the real target displayed
`Requests: 1` through `Requests: 4` in order. The two explicitly approved
early-XHR diagnostic rows remained failed in both modes with their earlier
empty pre-release snapshots. The page's literal raw totals are **ESM 39/42**
and **classic 40/42**; neither page is reported as Complete or as 42/42.

The ESM page has one additional raw false row,
`TR01-changed-111-header-framing-timing`: the first native readyState 2 and
readyState 4 observations
share `performance.now() == 12430.39999961853` ms, so the emitted predicate
`bodyAt > headersAt` is false. The same XHR row was created at state 2 with
`bodyReadyState: null`, then mutated by the real state 4 callback; all four rows
recorded the actual response headers and state 4 completion. The other three
ESM timestamp differences were approximately 0.40, 0.20 and 0.30 ms. Classic's
four differences were 0.20, 0.20, 0.20 and 0.30 ms, so its timing predicate passed.

I preserve the ESM row's raw failure. I assess the required final-completion
behavior as observed in both modes because the real XHR transitions to
readyState 4 and the ordered target response text completed; a positive
clock-resolution delta is not part of the source behavior or the Operator's
same-byte condition. The [High Resolution Time specification](https://www.w3.org/TR/hr-time/)
permits coarsened timestamps and requires chronological differences to be
nonnegative, not strictly positive. The [XMLHttpRequest states table](https://xhr.spec.whatwg.org/#states)
defines HEADERS_RECEIVED as state 2 and DONE as state 4, without requiring a
strictly positive difference between their timestamps. Therefore the false
`bodyAt > headersAt` predicate does not demonstrate an incomplete body or
product failure. This semantic judgment does not turn the raw ESM row green,
reclassify it as one of the two approved early-XHR diagnostics, erase its
value, or claim the browser page passed.

Under the explicit same-byte scope, I accept the bounded required behavior in
both candidate modes: all 37 original assertions, held-body and pending-origin
checks, release sequence and final XHR/body completion are supported. The two
early-XHR rows remain failed diagnostics, and the ESM strict-positive-timestamp
row remains a separate failed raw measurement predicate whose underlying
completion condition is proven. This bounded acceptance allows the already
approved continuation on the unchanged source to the remaining original S04
witness groups. It closes no TR row, does not accept the full 45+15 body map,
and does not authorize timed S11 before independent full S04 acceptance.

### Original group A: once, form activation and synchronous trigger emission

I reviewed the frozen five-path fixture diff at `97a6bbaaa2945d9f27ae6394d87c7ed542c1a5c2`
against the pinned bodies and the issued A contract before the root browser
run. I found no source-contract or fixture-design mismatch. The 39 expected
checks were accounted for by the per-case histories, synchronous listener
observations, response DOM and six receiver counts. The `foo` event for source
219 is an actual bubbling DOM `Event` adaptation; literal `htmx.trigger` and
`htmx.on`/`off` remain method-specific S09 obligations.

Root's primary receipt at SHA-256
`1ad812b97bf32e514c553cdd9224ff99709d37b7ce3630b2ac1228c09c2f0eb4` records
all three transports at 39/39, with matching assertion IDs, actual values,
expectations and pass states. The four once-click checkpoints for source196
remain at `Requests: 1`; source219's four click checkpoints remain at one,
then the bubbling `foo` Event reaches `Requests: 2`. Both plain and data-hx
forms retain `Click Me!` in the same task immediately after click and change
to `Clicked!` after the real HTTP response. The AJAX button synchronously
produces one BODY-observed `htmx:trigger` and one `configRequest` from its
actual owner before the HTTP wait, followed by `test 1`. The naked button
synchronously emits one owner-matched bubbling trigger and no request event.
Independent receiver reads agree at 1/2/1/1/1/0 per mode, with 18 actual GETs
total, expected HX request/target data, and a null naked-route record. The
exact no-dist suite and canonical `make check` both exited 0 at this source,
with 1,662 tests/76 steps and 482 docs, and clean detached source.

This accepts the bounded six A cases only. It does not close a TR row, accept
the remaining 45+15 source-body map, or change the S09 method/API boundary.
The current pending B–D receipts must be reviewed against their individual
DOM/state assertions before any broader conclusion.

### Original group B: twelve event-filter cases

I reviewed the immutable five-path diff at
`1b3dfb9795358b81c68be331be911c248a19a3ae` against the pinned twelve source
bodies and its 152-check accounting. It preserves the original Event reuse,
false/true mutations, target class/ID changes, click controls, and per-case
DOM values. The request/trigger observer deltas are sampled synchronously at
each stage before any wait; rejected stages have no identity checks, while
positive stages compare the actual event target with the owner Element. The
total reconciles as 24 stages × four metrics, 22 positive request/trigger
identity observations, 22 accepted method/HX-Trigger wire observations and
12 final count rows. I found no frozen source-contract mismatch.

Root's primary receipt records all three modes at 152/152 with identical full
assertion vectors (456 observations). The thirteen rejection stages preserve
`Not Called` with zero trigger events, configRequest attempts and receiver
count; all eleven accepted stages show `Called!`, one request and actual
owner identity. Source 381 observes the same Element after its ID changes to
`foo`; all three requests have both HX-Target and HX-Trigger `foo`. Source 408
uses the same Event with `bar` false then true. The other original transitions
remain separately recorded: 354 same-Event compound terms, 368 class add,
394 disabled-class removal, 429 global property change, 449 absent-to-truthy
global fallback, 499 empty filter, 528 nested bracket access, and 1183 the
original FORM `this` expression. Independent endpoint reads found 36 keys,
33 GETs, and the three 331 keys at zero/null. Existing 481/510 error evidence
and S09 direct method/API calls remain separate obligations.

Both exact no-dist `make test-suite` and canonical `make check` exited 0 at
this pin, with 1,662 tests/76 steps, 482 docs, build/lint and clean source.
This accepts only the bounded twelve B cases. It closes no TR row or the
remaining S04 45+15 assertion map; C and D still require independent review.

### Groups C and D and full source-map disposition

I reviewed the immutable C/D source at `8015ca734ecbdfa50f33d17c2c05186b6cf95a9b`
and the exact final root receipt (working SHA-256
`edd1a60b8cf0d39e9b226c3802b96f2715b62f0dafc91cd32ac3ee477048158e`). The
pre-CUA one-line correction from `8c2f557a` restores the original 1196 order:
`#outer` and its `#inner` descendant precede `#other`. The single inner click
then reaches the `second` and `other` owners through their distinct CSS
selectors, on one receiver URL, and updates both response targets. I accept
the 701 identifier substitution as a coordinated fixture adaptation: the
anchor element, previous-button/next-anchor selector relationship, linked
`hx-target`, and button-then-anchor action sequence are preserved; upstream
does not assert the literal ID value. The extra post-parent read of the
detached 755 child is supplemental; the source-critical live parent identity,
`bar` text and parent-zero checks occur before that separate positive control.

The C page's raw result is 122/126 in each mode. Preserve the four failed
`TR04-source-assertion-target-721-*initial-dom` checks: the fixture expects
`Not Called`, but its actual initial text is `Requests: 0`. The pinned source
starts with `Requests: 0`, so these are erroneous expectation strings, not a
runtime discrepancy. The body, owner and wrong-child negative actions each
show zero request attempts/count and retain `Requests: 0`; the accepted d3
target produces count1 and `Requests: 1`. I retain the literal page failures
and accept only those source-supported action semantics. D84 passed 12/12 in
each mode: parent `hx-trigger="keyup"` is retained, only the original child
button click runs, child firstChild remains `target` with
`unique-snowflake`, parent route is zero, and the isolated wrapper has exactly
two `snowflake` matches. Across C/D, the 8015 primary records 57 real GETs,
correct direct-key reads and the same source vectors in all three modes.

The full 45 ordinary plus 15 shared source map now has receipt paths for all
declared capabilities. The prior pinned groups cover parser/cache/defaults,
changed/once histories, errors, submitter ordering and focus controls; A covers
196/219, 11/262 and 1115/1130; B covers 331/342/354/368/381/394/408/429/449/
499/528/1183; C covers 540/557/570/583/596/610/624/638/684/701/721/755/
1196/1225; D covers disinherit84. The five parameter records map to 5d79
(127/173), ab096 (144/161), and the 259 nested-submit adaptation (185).
The eight native cancellation records map to 620b; removal-on-click 475 maps
to ab096; prior S02 inheritance/selector evidence remains separately
attributed. Source method calls remain S09, full value/validation policy S05,
the 23 timed records S11, and four queue records S06. These owners are not
passed S04 cases.

The original parameters.js:185 body clicks the nested SPAN, then calls the
private values helper. Root recovered the actual native action from the
in-app-browser transcript: at 22:31:11.446Z the upstream run used
`getByText('Native nested submit control', {exact:true}).click()`, and at
22:31:30.262Z the ESM and classic runs used the same exact leaf-text locator.
The frozen runner assigns that text only to its SPAN, appended inside the
submit button. Together with the actual trusted SubmitEvent, matching button
submitter, default prevention and POST body containing the nested button's
name/value, this supports the real descendant-click adaptation. It does not
claim an independently captured click-event `target` scalar. The private
values helper itself remains S09 and complete serialization remains S05.

## Independent six-row disposition

These are reviewer recommendations, not CDC closure. TR-01 is supported by
the full 22 parser vectors, 21 applicable listener arrays, 13 raw cache keys,
real default/alias actions and the source-mapped group A cases; effective
timed behavior remains S11, and private accessors remain S09. TR-02 is
supported by B's original filter transitions plus the prior 481/510 error
evidence. The static Chai 4.5.0 read for 1272 establishes only that the
upstream `should.not.equal(null, detail.source)` permits `undefined`; it is
not an executed S04 or S11 result ([pinned should interface](https://raw.githubusercontent.com/chaijs/chai/v4.5.0/lib/chai/interface/should.js),
[pinned equality implementation](https://raw.githubusercontent.com/chaijs/chai/v4.5.0/lib/chai/core/assertions.js)). TR-03 is supported by C/D selector,
target, consume and inheritance behavior plus prior native cancellation and
cleanup receipts, retaining the four 721 raw expectation failures. TR-04 is
supported by the changed/once/cache, reprocess, swap cleanup and wildcard
receipts, with the two early-XHR diagnostics and ESM timestamp predicate
failures preserved under the explicit same-byte scope.

TR-05 is supported by the five focused-value records, native defaults,
route/verb overrides, detached submitter cleanup, POST/GET ordering, and the
nested-span click provenance above. Full values serialization remains S05;
private values API calls remain S09.
TR-06 has the complete assertion map and exact final 8015 package/gate record:
real build/dist, generated-manifest bare-name consumer, no-import/core graph,
genuine staged-adapter IIFE, no-dist test suite and canonical Make all pass;
prior S01–S03 evidence is explicitly retained. The four per-mode 721
initial-text expectation mismatches (12 raw failures total) and the 111
diagnostics remain preserved and need explicit acceptance/disposition; they
are not product-failure evidence. Accordingly, I do not recommend closing
any TR row or accepting full S04 in this checkpoint. Timed S11 remains gated
on independent full S04 acceptance.

## Iteration08 result and final independent recommendation

This addendum supersedes the preceding provisional recommendation, while
preserving its contemporaneous evidence and raw outcomes. I independently
verified source `b9f0b7187d812823d6b4158810633f4ebb7a9851`: relative to
`8015ca734ecbdfa50f33d17c2c05186b6cf95a9b`, the only changed path is
`examples/htmx/arc03-trigger/runner.lykn`, and its complete diff is the four
approved initial-text arguments changing from `Not Called` to `Requests: 0`.
All IDs, actions, selectors, predicates, counts, waits and post-action expected
values remain unchanged. The correction aligns the initial DOM expectation
with the pinned source case's initial owner text; it changes no runtime or
product source.

I read the sealed root receipt, SHA-256
`05309eec4e6c2432319c9554fc60ff25c608f28ae280759c947d117faf711004`. Root's
independent compiler output for the changed runner
(`/private/tmp/lykn-p09-a03-gate.ssmkTR/s04-b9f0b718-runner-independent.js`,
SHA-256 `3ee1a22a7b496c4dc40a46182d7d2a840edef5cbbd3231d6bd0717ff23374e31`)
matches the served runner byte for byte and contains only those four literal
changes. Both complete HTTP graphs include the corrected assertion and use
fresh concrete module URLs; global graph SHA-256 is
`f59389d3b933a0d97d95664f09efe6ccd6b1757153b23f0c95c7eff20583cdc5`, ESM is
`d27e4bc6b174e4a13d9c6e8dc1328b7a75df8f7a5326ef508416ca46dee01ffd`. The
seven other served assets equal the retained 8015 assets.

On the original C group only, root ran one native Run in each of upstream, ESM
and genuine classic. Each run executed 20 programmatic clicks and two actual
Event dispatches. All 126 checks passed in each mode (378 total), with
identical vectors. The four corrected initial text checks each observed actual
and expected `Requests: 0`; the three negative stages remained zero and the
matching target produced count1 and `Requests: 1`. Root's independent readback
of all 45 fresh receiver keys shows 18 real GETs per mode, correct mode/run
routes, empty bodies and `HX-Request: true`; all three shared CSS histories
preserve the `second` and `other` owners and targets on their same case URL.
The original raw C122/126 outcomes and their 12 historical expectation
mismatches remain preserved at the earlier pin; they are superseded by the
corrected exact run, not rewritten.

The exact b9f0 standalone no-dist `make test-suite` passed 1,662 tests and 76
steps, and canonical `make check` passed those plus 482 documentation tests,
build and lint; both exited 0 on a clean detached checkout. The only source
change is the C fixture runner, so the unchanged D source and its prior
12/12-per-mode evidence remain applicable. Runtime, manifest, README and
package inputs are byte-identical to 8015; its previously reviewed build/dist,
generated-manifest consumer, no-import/core graph, genuine IIFE, and full
ordinary/shared behavior evidence retain exact-input applicability. D's prior
raw receipt remains separate; no D replay occurred in iteration08.

With the four fixture-oracle defects corrected and the full 45+15 assertion
map already reconciled, I now recommend accepting this bounded S04 slice and
support all six S04 criteria. TR-01 through TR-06 are supported by the mapped
source bodies and actual evidence recorded above. This recommendation retains
the earlier case111 timing diagnostics under the explicit same-byte decision,
all pre-correction C failures at their original pins, and the separate future
owners: private APIs S09, complete values/validation S05, queue policy S06,
timed/viewport behavior S11, and SSE Arc04. No S11 implementation or native
result is claimed. CDC owns formal closure and the S11 lease transfer; this
review does not claim complete Arc03 core parity or release readiness.
