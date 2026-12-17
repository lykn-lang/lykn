# Project09 S2 `__findAllExt` owner review 02

Date: 2026-12-17. Scope is read-only review of CC proposal02's exact case owners/evidence assignments and cross-owner consistency. No product source, canonical planning, or frozen bytes were edited. No new test, server, or browser execution occurred.

## Pinned inputs

- Proposal: `/private/tmp/lykn-p09-s02-case-dispositions-cc/disposition-proposal02-cc.md`, SHA-256 `d5e68e509bf37d3693d65f2bf2ffa93cfa638d32eae2374f8b8b1e0dd9304267`.
- Upstream: `b3ad39a947fe6ee48dd5e9958959e24964dac430`, exact `test/tests/unit/__findAllExt.js` and `src/htmx.js`.
- Arc01 matrix: SHA-256 `e608cd816190d03d6efcf47f3d9b996f973b3bfc8e86164909618d5fccdbee46`.
- Current S2 plan v1.8/refinement04 and Arc09 capability plan, including S10 assembled core parity.
- Frozen candidate under discussion remains `/private/tmp/lykn-p09-s02-static-review-01`, archive SHA-256 `6b88d18a915a07f5e128ad208ba7093c25342ff33b76968d419e3beda2f5d16c`.

## Exact owner/evidence split for all 35 cases

Pinned census declarations in `test/tests/unit/__findAllExt.js` are lines `3,10,16,23,31,39,47,55,63,71,78,85,92,99,105,114,122,128,135,142,148,157,164,175,182,192,198,206,213,220,226,234,242,250,262`.

**Five S2 native-oracle overlaps are planned, not observed S2 browser passes:** `3,10,16,105,128`. Current request fixture controls use CSS element/selector lookup, a mixed CSS/extended comma include, `closest fieldset`, and element-first selector calls. The GET include’s literal server query assertion is the planned discriminator for selected values and order; it has not run. These five limited overlaps do not cover other helper cases and no native/browser acceptance has run.

**One S2 request-relevant gap remains:** `234` is the upstream no-`thisAttr` call `__findAllExt(div, "this")`, which returns the source itself. Current prefix-meta and shadow controls use `hx-target="this"`, but runtime calls `find-all-ext(..., "hx-target")`; it follows the distinct `thisAttr`/attribute-owner branch. No current control exercises `hx-include="this"` (which calls without `thisAttr`). Retain `234` as S2 shared request-selector behavior and mark its exact case evidence missing; target-this source/browser behavior is not a substitute.

**Two S09 public API/source-seam cases:** `135` tests one-argument string selector overload on the private helper; `262` explicitly tests public `htmx.findAll` delegation. Candidate S2 does not expose this public method and its fixture makes neither call. Keep those IDs S09, not S03 or S2 browser proof.

**Twenty-eight shared helper cases remain unrun for assembled Arc09 S10 validation:** `23,31,39,47,55,63,71,78,85,92,99,114,122,142,148,157,164,175,182,192,198,206,213,220,226,242,250` plus `234` is not in this group because it is directly request-relevant S2. These cover next/previous scans, document/window/body, hyperscript selector parsing and protected commas, mixed/no-match/failing keyword results, global prefix, find/findAll scope, disconnected-root fallback, and shadow host resolution. Their implementation seam is shared with S2, but these exact tests are not passes from S2's current five planned native overlaps. Preserve S05 trigger and S06 target/swap consumer cross-references where relevant. Do not defer all 35 to S03 extension host; the matrix maps this file across ATTR-INHERIT, DOM-SWAP, SOURCE-SEAMS, API, EXT-HOST and package forms.

Case `242` specifically tests helper root fallback on a disconnected element. The S2 detached-source click check is different: handler returns before selector resolution. If `242` is later validated only as public `findAll`, retain S09 as API owner; otherwise keep it in the S10 private-seam assembled validation inventory. Either way the current detached-click control is not evidence for `242`.

Thus the requested bookkeeping is five planned native-overlap cases, 28 unrun shared helper cases (including the S2-relevant `234` gap), and two S09 API cases. “Planned” here identifies an existing candidate oracle mapping only; these are not observed browser outcomes or accepted S2 cases.

## Cross-owner consistency

- `test/tests/unit/__handleTriggerEvent.js:11` is S05 primary disconnected-source/trigger behavior. S1 accepted no-ingress evidence may be retained as a prior exact-applicability baseline, not relabeled as new S2 execution or omitted from its owner record.
- `test/tests/end2end/events.js:136,148` and `www/src/content/reference/02-headers/10-HX-Trigger.md` should use a consistent boundary: S03 primary for response-header receipt/extraction/handling; S05 cross-reference for triggered-event dispatch/detail semantics. Keep cases and reference aligned and avoid counting the same contract twice as separate primary ownership.

## Evidence boundary

This review is static provenance/owner reconciliation only. It does not validate the proposed native actions, prove any of the 35 cases passed, close S2 RF06, or accept source/browser behavior. Earlier HCON and backend receipts remain limited to their recorded bytes and scope.
