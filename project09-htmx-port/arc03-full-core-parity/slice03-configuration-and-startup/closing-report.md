# S03 closing report: configuration and startup

Canonical placement by CDC of the CC proposal committed at af6bbc36.
The original [proposal](artifacts/proposed-closing-report.md) is preserved.
This copy corrects its package-diff wording and root-relative evidence path;
Independent acceptance81258851 and [CDC reconciliation](cdc-verification.md)
adopt the bounded result below. Original proposal wording remains historical.

## Disposition

Bounded local completion at exact source candidate
`57b91ad06525380c4a8bb2a841a5bc4360663f16` on
`codex/project09-arc03-core-parity-verified`. Root's frozen browser/HTTP
packet and exact no-dist/canonical gates are green. Distinct review81258851
accepts all six written slice criteria; CDC reconciles their scope separately.
The larger Arc03 remains open.

The candidate includes the `da7f4c3` product implementation and narrowly
scoped Lykn fixtures. After `da7f4c3`, later commits in this slice are fixture,
observer and server changes in exactly five fixture paths; runtime/product
behavior is unchanged. Product defaults and S03 bootstrap/process behavior are
in `lib/htmx/runtime.lykn`; package/default consumer proof and root receipts are
indexed in [reproduction](artifacts/reproduction.md).

## Six acceptance rows

| Row | Accepted disposition | Evidence and boundary |
| --- | --- | --- |
| CS-01 — 36 exact config defaults and canonical mutable plain object | Pass | Actual cold generated-manifest consumer, defaults/export inspection, and native meta/external replacement compare object identity, plain prototype, old-object retention, nested sharing, and new runtime policy. External whole-object replacement intentionally does not rebind the Lykn named config export. |
| CS-02 — metadata replacement, identity, ordering | Pass | Native truthy-first, absent, false/null/zero, empty object, malformed, internal named binding, and a separate second request after external replacement. Malformed JSON logs and continues; DCL/load/BODY and true late-import ordering are separately observed. |
| CS-03 — startup indicator styles | Pass | Native default/custom class, nonce IDL/property, include=false removal, non-false control, exact CSS and one-style counts. Metadata is observed before style/process/load. This does not implement runtime request-indicator lifetime/counting (S06). |
| CS-04 — 15 current ordinary wildcard declaration behaviors and owned lifecycle | Bounded pass | Native click-only, delimiter/data forms, real POST parameter mutation, cancellation, `this`, multiline and multiple handlers, stable reprocess, innerHTML insertion, cleanup/replacement, shadow and actual disconnected-fragment discovery. Load/revealed dispatch for declarations 136/143 belongs Slice11. Declaration 222's exact public `htmx.trigger` call plus its appended-DOM sequence remains a S09 public-API assertion; actual DOM CustomEvents and replacement cleanup were observed separately, so this exact source sequence is not claimed as executed. |
| CS-05 — live allowEval and disable guards | Pass | Actual evalDisallowed event with no body mutation; static own/ancestor and dynamic success→disable→second native click for own/ancestor in upstream and ESM, with first handler count1, attribute on the intended owner, final count1, and one GET per route. Source order was inspected. |
| CS-06 — actual package/startup and affected prior behavior | Pass for this slice | Actual Lykn build/dist, clean staged package manifest consumer, cold/no-import/core checks, genuine browser IIFE, affected startup/query/request/swap regressions, and root's final exact no-dist suite plus canonical `make check`. The suite totals are not the full Arc03 declaration denominator. |

## Frozen 22-record map

The table distinguishes current behavioral evidence from retained future
owners. The list is the exact upstream source population read for this slice;
source presence alone is not treated as a pass.

| Source row | Proposed disposition |
| --- | --- |
| `hx-on-wildcard.js:11` click-only | Native click sets the expected boolean without request attributes. |
| `:18` dashed name | Native no-request click and handler marker; exact dashboard completion failure preserved and repaired. |
| `:25` configRequest parameter mutation | Real POST body includes `foo=bar`; actual response is swapped. |
| `:36` htmx-dash alias | Separate native POST route and exact parameter value. |
| `:47` double-colon alias | Separate native POST route and exact parameter value. |
| `:58` double-dash alias | Separate native POST route and exact parameter value. |
| `:69` event cancellation | Actual native click; zero request and unchanged DOM. |
| `:79` data prefix | Separate data-attribute native POST route. |
| `:90` handler `this` | Scalar equality to actual action element. |
| `:102` multiline handler body | Actual multiline object values are projected. |
| `:116` multiple handlers | Actual individual handler results projected. |
| `:136` load | Wildcard registration source is current; delivery composition is Slice11. |
| `:143` revealed | Wildcard registration source is current; delivery composition is Slice11. |
| `:150` deinitializes swapped content | Two real replacement requests, inserted controls, before-cleanup events, and detached old-node handler probes. |
| `:176` allowEval=false | Actual denial event once; author body remains absent; ordinary GET still completes. |
| `:194` innerHTML insertion | Original and inserted native handlers run on actual DOM. |
| `:222` cleanup after DOM update | Replacement cleanup and actual custom-event handlers are covered as separate real cases. The exact original `Another Div` then `htmx.trigger` sequence/public API assertion remains S09; not claimed as this exact execution. |
| `security.js:173` own static disable | Native click, no handler marker and no GET. |
| `security.js:180` ancestor static disable | Native click, no handler marker and no GET. |
| `security.js:188` own dynamic disable | Two native clicks; actual attribute before second, first/final handler count1, one GET. |
| `security.js:201` ancestor dynamic disable | Two native clicks; parent attribute before second, first/final handler count1, one GET. |
| `internals.js:212` absent metadata | Actual absent-metadata runtime behavior retained; the private `htmx._('getMetaConfig')` assertion belongs S09. |

## Evidence inventory and attribution

- `artifacts/reproduction.md` records source-readback, all retained compiler and
  fixture failures, the exact source/served tool hashes and final gate logs,
  per-row disposition, counts, and future owners.
- `artifacts/root-ui-receipts.md` is root-owned primary in-app browser/receiver
  evidence. It records exact served bodies, actual native actions, event traces,
  direct count reads and hashes; final fragment/dynamic results and gates are
  also indexed at the end of `reproduction.md`.
- `cc-prompt.md` and iterations 01–03 remain preserved. Iteration03 additionally
  records that Lykn compile and bare Deno check were insufficient for the
  duplicate emitted binding; real browser-target bundling detected it and the
  corrected outputs bundled successfully.
- The independent `artifacts/reviewer-report.md`, committed81258851, accepts
  all six bounded rows and explicitly adjudicates retained package applicability
  and future assertion owners. Root owns the final exact gates; CDC owns close.

On exact `57b91ad06525380c4a8bb2a841a5bc4360663f16`, root reports standalone
`make test-suite` from absent `target/lykn/dist` passed 1,662 tests/76 steps;
canonical `make check` passed the same suite plus 482 documentation tests and
the repository build/lint, both exit0 in a clean isolated checkout. See
`/private/tmp/lykn-p09-a03-gate.ssmkTR/s03-57b91ad0-no-dist-test-suite.log` and
`/private/tmp/lykn-p09-a03-gate.ssmkTR/s03-57b91ad0-make-check.log`.

## Limits and bubble-up

- The 17 wildcard rows, four security rows and one internals row form this
  slice's explicit 22-record map, not the entire Arc03 population. Arc03 still
  tracks 862 ordinary declarations plus one skip across 50 files; SSE's 28
  tests remain a separate arc.
- `load`/`revealed` trigger delivery now belongs to Slice11 after Slice04 per
  the arc-plan 1.5 crosswalk. Public `htmx.trigger/on/off` behavior, including
  the exact declaration-222 public trigger sequence and private internal API
  assertions, remains S09.
- All 11 `config.js` responseHandling assertions remain S07. Other declared
  defaults without an S03 consumer are schema/default evidence only, not an
  implemented history, validation, script, transition, or indicator policy.
- Request indicator concurrency/lifetime is S06; history is S08; actual SSE is
  Arc04. No full-core parity, release, or publication claim follows from this
  slice.
- The 74ab observer branch loss, the 85e fragment startup order, and b2e
  duplicate browser-driver binding are preserved failed fixture attempts. The
  exact 57b91 corrected native run is the relevant final evidence; none of the
  fixture failures is attributed as a product runtime defect.

**Final status:** accepted locally at57b91 with independent six-row judgment
and CDC reconciliation. Continue ordinary Slice04 under the existing authority;
full core, integration, release and publication remain outside this close.
