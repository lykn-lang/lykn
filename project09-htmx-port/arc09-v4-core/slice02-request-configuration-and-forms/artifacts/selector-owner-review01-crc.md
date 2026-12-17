# `__findAllExt` and cross-owner disposition review 01

Proposal reviewed: `/private/tmp/lykn-p09-s02-case-dispositions-cc/disposition-proposal02-cc.md`, SHA-256 `d5e68e509bf37d3693d65f2bf2ffa93cfa638d32eae2374f8b8b1e0dd9304267`. Authorities: Arc01 matrix SHA-256 `e608cd816190d03d6efcf47f3d9b996f973b3bfc8e86164909618d5fccdbee46`; pinned upstream `b3ad39a947fe6ee48dd5e9958959e24964dac430`; current S2 plan v1.8 / iteration04; Arc09 capability ownership including S10 assembled-core parity.

## Exact 35 declarations

The 35 IDs from pinned `test/tests/unit/__findAllExt.js` are:
`3,10,16,23,31,39,47,55,63,71,78,85,92,99,105,114,122,128,135,142,148,157,164,175,182,192,198,206,213,220,226,234,242,250,262`.

Primary owner/evidence disposition:

- S2 request-selector subset with current frozen native witness: `3,10,16,105,128`. CSS selection and element+selector calls are used by current target/include requests; the native GET include action combines CSS IDs with `closest fieldset`, and server’s exact query proves matched values and order. This is a bounded observed subset; it is not a runtime pass for the other 30 cases.
- S2 shared helper, no exact current case witness: `234`. Upstream test calls `__findAllExt(div, 'this')` with no `thisAttr`; candidate’s prefix-meta and shadow target controls use `target-for` → `find-all-ext(..., 'hx-target')`, which takes the distinct `thisAttr` collector branch. No current `hx-include="this"` action exercises the no-attribute branch. Keep as S2 request-selector behavior and mark missing evidence, not covered by target-this controls.
- S09 public API/source-seam cases: `135,262`. `:135` is the string-as-first-argument helper overload; `:262` explicitly exercises public `htmx.findAll` delegating to the helper. S2 candidate does not expose `findAll`; no current native action verifies either public call.
- Remaining shared helper variants retained for Arc09 S10 assembled-core validation, with consumer cross-references (S05 trigger selectors; S06 target/swap selectors), not an S03 blanket deferral or a claim of 35 S2 runtime cases: `23,31,39,47,55,63,71,78,85,92,99,114,122,142,148,157,164,175,182,192,198,206,213,220,226,242,250`. Current fixture does not directly exercise next/previous scans, document/window/body, hyperscript-style selector (including protected commas), global prefix, no-match/failing-keyword results, find/findAll scoping, disconnected-root fallback, or shadow-host lookup. `:242` is not covered by the detached-source no-ingress check: handler exits before any findAll resolution on a disconnected source. If later validated only through public API, retain S09 as the API owner; otherwise S10 owns the assembled private-seam validation. In either case do not call it a pass from S2's detached-source control.

This semantic split matches the matrix’s dual reverse-map rows for `unit/__findAllExt.js` (V4-ATTR-INHERIT/V4-DOM-SWAP/V4-SOURCE-SEAMS and V4-API/V4-EXT-HOST/V4-PACKAGE-FORMS) better than assigning all 35 to S03 extension host. S2 may own the shared implementation it uses, while exact unsampled behavior stays explicitly open for S10 and its consuming slices. S03 owns extension/response host behavior, not every helper declaration in a file that is also used by extensions.

## Cross-owner corrections

- `__handleTriggerEvent.js:11` remains S05 primary disconnected-source/trigger behavior. S1 accepted no-ingress regression evidence may be retained as prior baseline evidence only when byte/applicability is exact; it is not a new S2 execution or a reason to omit the case.
- `end2end/events.js:136,148` and reference `02-headers/10-HX-Trigger.md` need one explicit boundary. Recommend S03 primary for response-header receipt/extraction/handling (response host); S05 cross-reference for triggered event dispatch/detail semantics. Apply the same split to both cases and reference disposition, rather than listing the page only under S05 while cases are S03.

Evidence level: pinned source/matrix/plan/candidate static inspection only. No source or canonical edits, no new tests or runtime/browser execution, no candidate or RF acceptance.
