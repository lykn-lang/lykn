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

## Current status after interim updates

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
