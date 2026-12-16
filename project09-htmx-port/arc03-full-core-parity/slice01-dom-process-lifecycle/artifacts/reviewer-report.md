# Independent reviewer report

## Final bounded verdict

All six scoped S01 ledger criteria are supported in final candidate
`1539449b40084f9973a742a71a456ed20d790a6a` on
`codex/project09-arc03-core-parity-verified`; I found no blocking source or
package defect. The native acceptance rows are supported by root-attributed
browser receipts, and the exact final repository gates passed. This does not
accept the whole Arc03 arc or full core parity. Individual upstream assertion
gaps remain explicitly assigned to their future owners, and the ordinary
862-case denominator remains an arc-level obligation.

Reviewer: `/root/slice01_cdc/arc03_review`, independent reviewer (Luna 6/high)
under the recorded Autonomous Mode arrangement. The implementer owns source;
CDC owns plans; root owns native browser actions and exact Make gates. I made no
product-source changes. The final source worktree was clean at `1539449b`.

## Source review

I reviewed the full S01 source diff from opening `fede5999b6b40bc4e35637e7edf95ae759445345`
through `42ab1325`, including `lib/htmx/runtime.lykn`, its README and the three
Lykn browser fixture files. Upstream comparisons used frozen htmx
`fa978b24e75fb03c137bf2cdae4fef0e711cf8a1`.

The provisional `62c534d0` target-miss event omitted upstream's own
`detail.error`. I reported that against the `htmx:targetError` payload contract;
`7da10a16` adds `error: "htmx:targetError"` beside the actual target selector,
and the final source preserves it at `lib/htmx/runtime.lykn:453-456`. The
signed-32 attribute-hash step, live `Element.closest` disable check and owned
changed-node collection at `:338-391` and `:413-434` match the documented
iteration corrections and upstream behavior. I found no further blocking
source issue in the reviewed snapshot. Full generic error/logging/extension
behavior remains outside S01 and must not be inferred from the target-error
fix.

The correction path preserves the original proposal branch at
`357e61cc564998743f79bece486c09f861bfa7ca`. The verified successor's recovery
commit `76088efa38662fb37193d77f18473ec74cd9807f` has the same complete tree
`4cf0e98ac85029204536e5e7e50856ec387c4489`, starting from the released opening
commit; the old proposal branch was not rewritten. Final `1539449b` adds only
the two Lykn drivers and observer fields for own-element dynamic disable
controls. `git diff --check` is clean. Product runtime, package entrypoints,
package metadata and classic bundle inputs remain unchanged from `7da10a16`;
the only intervening server delta is the corrected path to the pinned upstream
asset, whose SHA-256 is
`d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717`.

## Independently reproduced package checks

I archived exact source `7da10a16` into clean scratch
`/private/tmp/lykn-p09-a03-review-final.FvaprI`; this is the last product-code
revision before the fixture-only `42ab` change. Tool hashes matched the prompt:
Lykn CLI `419ea3e2801ba68da853f63bc0b4b2095250d4a44be999afa6e6c30b4d656034`
and Deno 2.9.6 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`.

- `lykn build` and `lykn dist` both exited 0 and built/staged all four workspace
  packages, including `@lykn/htmx`.
- A fresh Deno workspace copied the staged package to
  `consumer-manifest/packages/htmx` and declared that directory as its workspace
  member. A compiled Lykn consumer imported `@lykn/htmx` by package name, using
  the copied package's generated `deno.json` name and root export. Deno resolved
  the import to staged `mod.js` and then staged `runtime.js`; `deno run` passed
  checks of default/named runtime identity, version, config and `process(null)`.
  `deno info` showed only those two package modules, with empty redirects and
  npm package sets. No hand-written map to `mod.js` was used for this check.
- With the package still present in the same consumer workspace, a separate
  no-htmx-import Lykn consumer ran successfully. Its Deno graph contained only
  its own consumer module, with no package body, redirects or npm packages.
- The pinned Deno classic bundle command against staged `browser.js` exited 0,
  bundled two modules, and emitted the experimental-bundler warning. The
  39.61 KB IIFE had SHA-256
  `2da40089c47ffb4a22df78c15cc88a62ea4ac016adb34ba2c59048f7d8162f83`; static
  inspection found `globalThis.htmx` assignment and no ESM exports.

The staged hashes were `mod.js` `89b8ed5031f966b97cef1483a86ebbcfd2e066398c8887ce148cd3fe5718d6fc`,
`runtime.js` `e987009af846018d945b5ef0b3d6394bdff5de0d66f60c413e53cc7316a66de3`,
and `browser.js` `8f47d7550563c99074b3b453f115ade1476d237b8987754c6d73282084b9457b`.
These package results apply to final `1539449b`: the intervening source deltas
are fixture-only, and I independently confirmed that runtime, README, package
metadata, Deno manifests and Makefile have no changes from `7da10a16`. Root's
final served runtime and IIFE hashes match the independently reproduced bytes.
Generated outputs stayed inside the scratch archive.

## Native evidence inspected

I inspected root's primary receipt in
[root-ui-receipts.md](root-ui-receipts.md); browser execution is attributed
to root, not to my context. It records eight native clicks on fresh pages in
ChatGPT's in-app browser against the exact `42ab1325` fixture: three initial
startup modes (upstream, staged ESM, classic IIFE), one late staged-ESM import,
and local/inherited missing-target cases for upstream and ESM. The three
ordinary startup modes recorded DCL at `interactive`, before/after processing,
one BODY-targeted `htmx:load`, then `window.load` at `complete`. The late import
recorded BODY processing and load after complete, with no explicit `process`
call. Each startup click produced one bodyless GET and the changed response.
The four target-miss clicks produced zero business requests, preserved
`initial-target`, and recorded the exact own error string, selector, connected
event target and `detail.elt`. Root's directly read HTTP counts and served-byte
hashes are retained in that receipt.

The later dynamic batch on the verified complete tree covered 35 fresh native
actions: 16 upstream/ESM pairs and three genuine classic representatives. It
matched request/method, target, response, process/cleanup phases, swap targets
and connected/detached completion in the paired routes. The final successor
then added and root exercised four more native own-element actions: upstream
and ESM `own-dynamic-disabled` each showed a post-init own `hx-disable`, a
process pair, action-time cleanup, zero requests and unchanged target; upstream
and ESM `own-reenabled` each showed cleanup, explicit process restoration,
one bodyless GET and the mutated target. The final served runtime and classic
hashes equal the earlier independently reviewed product bytes. Root directly
read all final HTTP counters and released the fixture.

These observations establish the listed behavior in that browser and fixture;
they do not establish cross-browser startup timing or the broader configuration
surface. Root ran standalone `make test-suite` with generated dist absent and
then canonical `make check` at exact final `1539449b`, both exit 0 from a clean
detached checkout. Each corpus run passed 1,662 tests and 76 steps; `make check`
also passed 482 documentation tests, Rust, build, lint and the committed-path
check. The exact log names and locations are recorded in the primary receipt.

## Ledger status and remaining work

| Row | Final bounded review disposition |
| --- | --- |
| DL-01 | Supported for the observed normal upstream/ESM/classic and late-ESM routes; no broader startup/config/timing claim. |
| DL-02 | Supported for the criterion's bounded public-process behavior: changed-verb re-init, stable idempotence, selector/Text processing, and live callback mutation with before/after ordering are observed. Case-level limits remain: the native mutation route uses GET, whereas upstream `events.js:495` changes `hx-post`; retain that method-specific POST assertion for S05. `api.js:405`'s initial successful PATCH before DELETE remains partial for S05. OuterHTML inserted-content process assertions at `events.js:477/514` remain pending their actual insertion path. |
| DL-03 | Supported for own/ancestor/custom disable, action-time dynamic cleanup without process, disabled cleanup, and explicit process restoration. The four final own-element cases are root-attributed and directly counter-checked. |
| DL-04 | Supported for the ledger criterion: adjacent ordinary target, `this` ownership, inherited owner/presence-alias boundary, data alias, and local/inherited targetError projections with no request on misses are observed. The separate CSS-parent selector assertion at `hx-target.js:20` remains with S02; extended selector grammar remains later. |
| DL-05 | Supported by independently reproduced build/dist, fresh generated-manifest consumer, no-import graph and classic artifact checks at `7da10a16` with unchanged product inputs, plus root's exact-final no-dist suite and canonical `make check`. |
| DL-06 | Supported as scoped. The 17 assigned Arc01 identifiers were reviewed individually against the pinned case index, source bodies and native/assertion receipts; failures, assertion-level partials, independent review, and future-slice boundaries are retained explicitly. `api.js:423` remains the current S04 dependency. This row does not claim execution of all 862 ordinary cases or final full-denominator reconciliation; the one skip remains separate and SSE28 is outside Arc03. |

### Review reconciliation

An earlier reviewer draft marked DL-02, DL-04 and DL-06 partial because some
individual upstream assertions were not reproduced literally. On rereading the
actual ledger verify fields, that conflated case-level disposition with the
bounded criterion: DL-02 asks for changed verb/path, selector/Text and live
mutation behavior; DL-04 asks for inherited owner/presence-alias and no-request
target-error behavior; DL-06 asks for a scoped assertion map that preserves
failures, review and boundaries. The native evidence and honest row mapping meet
those criteria. The method-specific POST/PATCH cases, CSS-parent case and
outerHTML insertion cases remain partial at case level with their future owners;
their partial status does not make those ledger criteria partial. Full FC-01
denominator reconciliation remains separate. An earlier report draft called
`api.js:423` an S03 dependency; that was the pre-v1.1 ownership, and current
Arc03 ownership is S04 after the slice split.

This is independent acceptance of the six bounded S01 ledger criteria and the
exact final candidate gates. It is not Arc03 full-core acceptance. Preserve the
case-level partial assertions and future ownership above in subsequent
ledgers; do not promote native GET mutation evidence into the distinct upstream
POST assertion or treat the scoped 17-case map as denominator reconciliation.
