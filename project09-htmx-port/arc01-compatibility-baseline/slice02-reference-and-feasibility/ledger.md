# Reference and feasibility acceptance

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| HF-01 | The pinned upstream pair performs native GET selection and a real named SSE lifecycle | In-app browser and loopback server evidence, including actual streamed message and terminal closure | correctness-grade | HB-02 | done | [Verified](crc-verification.md) | Official source binaries must match S01 identities. |
| HF-02 | The pinned Lykn CLI produces a working browser interop sentinel and its distribution boundary is observed | Actual guard, target selection, swap and SSE comparison, plus compiled artifacts and classic-script result or identified prerequisite | correctness-grade | HB-03 | done | [Verified](crc-verification.md) | Scope is one comparison, with exact compiler/tool receipts. |
| HF-03 | A real `lib/htmx` workspace builds and stages all required entrypoints | Actual Lykn build/dist, workspace-native fresh consumer, distinct root/SSE and sibling outputs, failing control | correctness-grade | HB-04 | done | [Verified](crc-verification.md) | Source sibling starts with the established `./helper.js` spelling. |
| HF-04 | Import and retained contribution differ correctly in all three cases | Real resolver graph plus exact fixture output and bundled-body/runtime checks for none, core only, and both | correctness-grade | HB-04 | done | [Verified](crc-verification.md) | Attribution is bounded to the staged specimen. |

## Prepared v4 rows — open, unissued, unexecuted

The HF-01–04 rows above remain the accepted v2 ledger exactly as recorded.
These proposed rows do not inherit or reuse their done statuses. See the
unissued v4 amendment in `slice-plan.md` and Slice01 candidate handoff.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| V4-HF-01 | Native request/context, mutable pre-encoding hook, selected fragment, sibling preservation, cancellation and real error | Real browser plus shared loopback receipts, DOM and event order | correctness-grade | V4-REQUEST-CONTEXT / V4-DOM-SWAP | open | — | No mocked fetch or synthetic service; retain Response consumption boundary. |
| V4-HF-02 | Superseded request cannot overwrite; browser history restoration refetches | Held real response, replacement receipt, back/forward DOM and server log | correctness-grade | V4-HISTORY / V4-TRIGGERS | open | — | Separate abort from history-cache behavior. |
| V4-HF-03 | Finite POST stream releases request ownership before EOF; persistent GET covers named/unnamed behavior, cursor and cleanup | Real streamed bytes and server-observed reconnect headers; indicator/queue/finally evidence | correctness-grade | V4-SSE-TAKEOVER / V4-SSE-CURSOR / V4-SSE-ASYNC-CLEANUP | open | — | Do not infer release from `after:request`; see source control-flow witness. |
| V4-HF-04 | Lykn host interop and staged package behavior match bounded root/SSE fixtures and fail the broken-sibling control | Real lykn build/dist, generated consumer resolution/output and native runtime observations | correctness-grade | V4-API / V4-EXT-HOST / V4-PACKAGE-FORMS | open | — | Use current pinned source; preserve guarded ESM/classic distinction; no historical binary substitution. |
