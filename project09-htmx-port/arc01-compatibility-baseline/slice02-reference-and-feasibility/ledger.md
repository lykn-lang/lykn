# Reference and feasibility acceptance

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| HF-01 | The pinned upstream pair performs native GET selection and a real named SSE lifecycle | In-app browser and loopback server evidence, including actual streamed message and terminal closure | correctness-grade | HB-02 | done | [Verified](crc-verification.md) | Official source binaries must match S01 identities. |
| HF-02 | The pinned Lykn CLI produces a working browser interop sentinel and its distribution boundary is observed | Actual guard, target selection, swap and SSE comparison, plus compiled artifacts and classic-script result or identified prerequisite | correctness-grade | HB-03 | done | [Verified](crc-verification.md) | Scope is one comparison, with exact compiler/tool receipts. |
| HF-03 | A real `lib/htmx` workspace builds and stages all required entrypoints | Actual Lykn build/dist, workspace-native fresh consumer, distinct root/SSE and sibling outputs, failing control | correctness-grade | HB-04 | done | [Verified](crc-verification.md) | Source sibling starts with the established `./helper.js` spelling. |
| HF-04 | Import and retained contribution differ correctly in all three cases | Real resolver graph plus exact fixture output and bundled-body/runtime checks for none, core only, and both | correctness-grade | HB-04 | done | [Verified](crc-verification.md) | Attribution is bounded to the staged specimen. |
