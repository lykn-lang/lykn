# S05 iteration11 independent CRC readiness

## Frozen identity and exact change

Source commit `4fe7f72e9412716337a6a33fa0595b85c18b2220`, parent `bcafed3a4eebf09d6028cc9f1bb522d5510e7337`, tree `a158326df29db605bf2eb7a86cf10a41c23077e8`; the source worktree is clean. The only changed source path is `examples/htmx-v4-host/fixture/trigger-host.lykn`, SHA-256 `a422e4079798e32bcbe4b5ad726e6fa8b0d295a2a966bcd6841cfe59273f26d3`. Diff from iteration10 contains exactly two Boolean predicate substitutions at source lines 965 and 1433.

Normal emitted host `examples/htmx-v4-host/target/lykn/build/htmx-v4-host/trigger-host.js` SHA-256 `695a320f513d6f20b3146e2ff3bdbc3e8c9f0211c64e37c10ebcac9e0b9fba1a`. Root05's copied host has the same hash. Root05 manifest SHA-256 is `ac2e1d5be1dc902a436361793ca4e89ac2bb93d1060860098b03c0b84ed4cf98`; direct comparison with retained root04 manifest showed only the trigger-host output entry changed. The remaining copied inputs retain their prior byte applicability.

## Independent semantic disposition

Pinned cleanup removes `data-htmx-powered` before dispatching `after:cleanup`, then force-deletes `_htmx` after the callbacks return. Accordingly the event-time capture remains raw `_htmx` present, marker absent; post-return checks retain raw `_htmx` absent, marker absent and zero before/after-process deltas. Iteration11 changes only the two failure arms: the finalizer at emitted `trigger-host.js:1038` and immediate check at `:1468` now fail when the event-time marker is true. The record capture, post-return checks, all14 case predicates, detached scalar result record and PASS order are otherwise unchanged from the independently reviewed iteration10 host.

No new source/emission discrepancy found in the approved scope. This confirms the narrow source/emission/copy readiness only; it does not establish a native result.

## Gate and native boundary

CDC reports the exact one-file Lykn check, Lykn lint, normal example build, emitted Deno lint and emitted Deno check all exited 0, with direct raw captures. Root05's known asset/accounted-zero guard passed before any IAB action. No iteration11 case action or result has been observed yet. The previous iteration10 W01/W02 positives and W03 cleanup-oracle stop remain historical results for the prior host hash. Root exclusively owns the upcoming four-mode upstream-first browser matrix; all S05 acceptance rows remain open.
