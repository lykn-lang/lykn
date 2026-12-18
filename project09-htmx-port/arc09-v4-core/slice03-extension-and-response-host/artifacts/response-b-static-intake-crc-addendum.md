# B intake static CRC addendum

Date: 2026-12-18

## Disposition

Static intake is clear for the selected 238-case projection and existing owner/denominator crosswalk. No discrepancy found. This is not a B source review, behavioral result, or acceptance/refinement return. The B source/protocol freeze and native evidence remain pending; no mutable B implementation was inspected.

## Projection check

Issued canonical prompt: `/Users/oubiwann/lab/lykn/lang/.worktrees/planning/project09-htmx-port/arc09-v4-core/slice03-extension-and-response-host/cc-prompt-iteration05.md`, SHA256 `3f2c2d8c946f0dbf43e772de8298fb9d6781c1b923188a8a73fc793383523710`. Frozen input projection: `/private/tmp/htmx-v4-b-intake/selected-238-projection.txt`, SHA256 `721f4a3c6745dc2a9de90bff40b82af60c4900727a675ecb062e913b04d93e89`.

I filtered the exact canonical Arc01 `v4-static-case-census.txt` by the eleven paths enumerated in prompt05, then compared the resulting declarations against the projection. Both files have 238 lines and the same SHA256 (`721f4a3c…04d93e89`); sorted direct comparison is also identical (SHA256 `e84ea1ff941f6c30a3d32d33cd8da91940e073e6fc122c0a55f488e012182435`). Each prompt count matches the projection:

- `bootstrap.js` 27; `parseInterval.js` 14; `__extractHxHeaders.js` 6.
- `__handleHxHeadersAndMaybeReturnEarly.js` 12; `__handleStatusCodes.js` 10; `__handleTriggerHeader.js` 16.
- `__trigger.js` 14; `trigger.js` 8; `process.js` 22; `__attributeValue.js` 7; `swap.js` 102.

This establishes exact selected locators and declaration text, not execution. All rows are fully path-anchored, so the projection remains partitionable by file without losing source identity.

## Reused accepted owner and denominator evidence

I reused the already accepted immutable reconciliation at canonical `slice03-extension-and-response-host/artifacts/s03-rf06-owner-census-consistency-crc.md` (SHA256 `670992f87d9157150a782d540d6130a3df84cec828ffd7e81b7c17712cd645b9`) and the S2 close/owner correction records: `selector-owner-review02-crc.md` SHA256 `f5209d840d068023805c93b787a4b58d089db618c2d7f61d03c60c9110170878`, `denominator-review01-crc.md` `cd8b46fad14b4a632b33f2f127c0ffd265d22c91a2f67b928457098aeb1c7643`, S2 closing report `1aaa513452ca40b95d9671ce239c26d2f03137eee4f248bf0df2003bbfbd902c`, and S2 CRC `70de552789cb6e326449b6b76e880c76c162d8653f79de41aa5c44528288a2e6`. The underlying Arc01 1846 census, 128-reference roster, per-file counts and skip-site hashes still match that report's recorded inputs.

Those accepted records keep the denominators and owners distinct: 1846 census declarations, 88 configured runner files/per-file counts, and 128 reference paths; 2 lexical `it.skip` declarations and 8 separate runtime `this.skip()` sites (6 conditional, 2 unconditional). They do not claim all census declarations ran. The 23 config member map is unchanged, with S03 owning `extensions` and `noSwap` in the existing crosswalk. The 15 internal extension fields and separate 15 public Htmx fields remain distinct inventories; four internal fields are assigned to S03 and the other eleven retain their documented later owners.

S2's accepted `__findAllExt` owner split remains: five planned overlaps are not observed passes; case234 (`__findAllExt(div,"this")` without `thisAttr`) is still request-relevant and unrun under S2 primary ownership with S10 assembled validation; the other 27 shared variants remain unrun S10 cases with S05/S06 references; two public/internal selector API cases remain S09-owned. The five hostile HCON pollution cases remain source-only guards, not runtime evidence. These records and current prompt agree; no ownership moved to S03.

## Current evidence boundary

Projection and crosswalk preparation do not prove the B controls, source APIs, status/header behavior, candidate native behavior, or final package/source readiness. Wait for the coherent B freeze and its actual per-case gates before reviewing. All eight Slice03 RFs remain open.
