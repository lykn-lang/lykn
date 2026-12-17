# Candidate-classic first-GET diagnosis — 41bd

Reviewed 2026-12-17, diagnosis only. Source HEAD is `41bd5482acf177c166fe064455b5f02a6499436a` on `codex/project09-arc09-core`, clean at inspection. I did not modify source, access the browser, or probe the stopped service. The earlier upstream-classic calibration PASS remains separately recorded in `native-calibration-upstream-classic-v1.md`; it is not contradicted, because that run exercised the vendor control mode.

## Evidence identity

- Root native primary `/private/tmp/lykn-p09-a09-s01-iab41.4xipc8/primary-41bd-candidate-classic-get-failure.md`, SHA-256 `bd79ae21e1968257b6b225574aefec1d35ef4c6f0dd1a35846fa03556a13a4ee`.
- Root native JSON `/private/tmp/lykn-p09-a09-s01-iab41.4xipc8/candidate-classic-failure.json`, SHA-256 `21e5665d1007143abe14d6fc8c1c60a59d2c325212098c8e7b5041995501c275`. It records `applicationEntryCount: 0`, page/settled cutoffs `0/0`, and empty entries, completions, and ACKs for run `ba7c04db-9c29-46c6-ac03-13e93d263bf0`.
- Actual source: `lib/htmx/v4-runtime.lykn`, source lines 414–426. The actual native kernel JSON `/private/tmp/lykn-p09-a09-s01-iab41.4xipc8/candidate-classic-v4-runtime-kernel.json` is SHA-256 `5d6f02bc1413862b432e569bf3074b1e960252ac196afdb21127533036d4e781`. Actual direct generated JS `/private/tmp/lykn-p09-a09-s01-iab41.4xipc8/candidate-classic-v4-runtime-direct.js` is SHA-256 `6d13c308acba2c3b0aaf9215c05fb13d98f1888371ccdaa9e3368b3377a0d1eb`; it byte-matches staged `target/lykn/dist/htmx/v4-runtime.js`.

## Root cause

**Blocker — request issuance is unreachable from `request`.** In `lib/htmx/v4-runtime.lykn:414–426`, the call `(await (issue-request ctx))` is placed after the GET/DELETE serialization `if`'s branch forms, rather than as the next expression in the enclosing config-request success block. The native kernel JSON makes this visible: within the GET/DELETE `if` node, after its condition and the serialization block, it has a fourth operand at lines 10620–10639: `(await (issue-request ctx))`. That is the malformed tree shape.

The compiler's generated JS for `request` (direct and staged byte-identical) at lines 428–446 serializes GET/DELETE action/body and has the non-GET `else` branch, then closes the config-success block and returns `null`. It contains no `await issueRequest(ctx)` call in this function. The separate `issueRequest` definition exists at lines 326–392 but is unreachable from the native `request` path. The actual candidate-classic GET therefore emits `htmx:config:request`, applies the observer's method/action mutation, and then returns without issuing fetch; it cannot emit before-request/finally or a wire receipt. This matches the native primary's one config event followed by timeout, enabled control/inactive indicator, unchanged target, no page navigation, and the JSON's zero-ingress receipt.

The failure is in shared runtime library source and its compiled request expression, not in the observer, server, or the browser's receipt oracle. The upstream-classic PASS remains valid calibration evidence for unchanged upstream behavior; it does not validate Lykn runtime behavior. No candidate runtime RF is closed by it.

## Review boundary

This diagnoses the first candidate-classic GET only. No additional mode was run or inferred. The operator-authorized repair prompt may address the minimum call placement in `lib/htmx/v4-runtime.lykn`; the observer and server evidence should remain versioned and intact. The exact repaired source still needs independent source/emission review and the guarded native first-GET receipt before expansion to further modes. All RFs remain open pending the slice's required evidence and review.
