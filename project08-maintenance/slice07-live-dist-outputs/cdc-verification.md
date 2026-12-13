# Independent verification

2026-12-13. Luna/high independently reviewed implementation
`02070b35bc0585b864402203924635104a281df0` and guide-only final head
`bd47c3e9e46823e4e49c9e8ca3050356a859028f`. The reviewer confirmed
that the sole final change to `docs/guides/15-lykn-cli.md` preserves the
verified behavior and the LD evidence carries forward. CDC ran the full
gate at both exact revisions.

| Row | Verdict | Independent and corroborating observations |
| --- | --- | --- |
| LD-01 | Verified | Exact candidate real CLI fixtures passed 4/4. A warmed runtime package excludes the removed JS and declaration from dist. A current nested authored file still stages byte-for-byte and Deno can check the result. |
| LD-02 | Verified | The reviewer directly checked warm macro staging and ran package kinds 6/6 and plugin project 8/8. The isolated private cache completed four plugin package dist cases and lacked network access for two JSR dependencies needed by four others. CDC ran all eight successfully in the exact full gate with the established toolchain cache. |
| LD-03 | Verified | Direct independent warm replay switched an older-mtime authored JS file into the reused generated path. CDC resolved the staged root and two subpaths in a fresh Deno consumer without remote access, printing `live handwritten authored now`. |

Independent binary SHA-256
`651d3672396ee6953c55f9b2fe11c97f8de43e13741dc55149febf8ca98f2c57`
identifies the frozen CLI built at the implementation source. The
[reproduction record](artifacts/reproduction-and-verification.md)
contains exact revisions and the separate final gate receipt.

The three ledger rows match the original assignment. Source ownership
and staged content are verified through the real production routes.
General build-cache ownership and retention have their own future
decision. Release and planning publication for this maintenance slice
remain separate from the completed #11 actions.
