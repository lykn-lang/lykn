# S05 source return 01 correction: no-fix CRC

## Frozen source change

- Reviewed commit `c7c7064e8c9e46f604854c210be465c3cc801176`, tree `c314fa09092d44fdb28cd3c33478f8e367297f10`, parent `291dd9f612d96d357a4247c6322f9f63f617d34d`.
- The commit changes exactly one tracked path, `lib/htmx/v4-runtime.lykn`, SHA-256 `53d987f72e22210f05ffd703f8db3eb9153961437ac0a79f75319364f90a5cde`. The updated normal output is `target/lykn/build/htmx/v4-runtime.js`, SHA-256 `8a1bc2cae14ad803daf2c1296fab24b72aee9b80d285e54fc918d57758fc8ed8`.
- The other initial tranche inputs remain unchanged: parser source SHA-256 `a0dac384df0fada7a1fe0221bb5309760a2d94edbc34d47e82cc243fdcfc9ded`; parser test SHA-256 `59f3569298a6a5ac023dc7beb3bd65f1053797f68d0b0933b7861d6b6cc863d4`.

## Disposition of the finding

The correction in `v4-runtime.lykn:1120–1128` derives an optional `target-type` and `target-value`, applies the same checkbox/radio exclusion as pinned upstream, and passes the original target and derived value into the original `WeakMap.has/get/set` operations. Emission at `v4-runtime.js:1327–1340` has the same shape. For a targetless `CustomEvent('load')`, the derived type/value are `undefined`; the predicate proceeds and the actual `WeakMap.set(null, undefined)` retains upstream's native `TypeError`. It introduces no substituted key or manually synthesized exception.

For non-null targets, checkbox/radio events still bypass changed-value bookkeeping; other targets still compare the same stored target value and return before `once`/callback on a duplicate. The callback, once removal, and enclosing handler scopes are otherwise unchanged in this patch. No adjacent null-target optional-access divergence appeared in this corrected block.

## Evidence and limits

I reviewed the exact source diff and normal emitted code against pinned upstream `src/htmx.js:758–770,851–854` (commit `b3ad39a947fe6ee48dd5e9958959e24964dac430`, hash `479f2bebbfaae2d6c20579b21adc38fdfcd21215842fa4faa78180764265095b`). Author receipt `/private/tmp/lykn-p09-s05-cc/return01/return01-receipt.md` records the check and lint exits 0 and normal build exit 0 after an initial sandbox EPERM; it retains the initial syntax failure and denied build logs. The parser test was not rerun. This CRC did not run tests, builds, browser or server actions.

The required native `load changed` discriminator remains pending: real connected action through `process`, caught native TypeError constructor/name, no HTTP arrival or `after:init`, plus an independent plain-load positive witness. This review does not close an RF row or accept the candidate.

The author receipt records that all eight fixture hashes were identical before/after the source-only window. At this later read, all eight paths remain untracked; three fixture files have newer mtimes and different hashes than that window's receipt, consistent with subsequent authorized fixture authoring. The source commit itself contains no fixture path. I make no claim about later fixture bytes beyond the current untracked status.
