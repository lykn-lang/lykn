# Addendum to S05 ordinary host control-flow CRC — return 05

This addendum corrects facts in `/private/tmp/s05-ordinary-controlflow-crc-return05.md` (original SHA-256 `69153807bdc39dea795f5b754c16e66c6df44b827af1a443daae9c6534a020b5`). The original receipt is preserved unchanged.

## Action and source-reference corrections

- Root03 did observe one browser action: a trusted click on **Run parser corpus**. The first literal `click` case matched, then the in-loop 45/44/45 aggregate failed. No onTrigger action, Validate action, later corpus case, app request, or PASS was observed. The original receipt's “no individual S05 case action” wording was too broad: the parser corpus control itself was clicked, although no product trigger case action was performed.
- G1 request observations are Map writes at source `trigger-host.lykn:439–440`, not 482–483. Its source-side finalizer uses `get` (source around 975–978); emitted JavaScript `trigger-host.js:1037` has the defective bracket reads. Emitted Map writes are at `:473–474`, not `:482–483`.
- The L3 cleanup witness is created as a plain object and saved in the cell at source `trigger-host.lykn:566–573` / emitted JavaScript `:644–646`. Force processing retrieves the already-unboxed object at source `:1614` / emitted `:1628`; the following predicate incorrectly looks for `cleanup.value` (emitted `:1629`).
- L1 source initializes the numeric counter at `trigger-host.lykn:1422`, embeds its numeric increment in the actual guest handler at `:1428`, and reads it as a property in the final predicate/record at `:941` and `:1498`. The emitted JavaScript changes the final predicate and ready record into calls at `trigger-host.js:1008` and `:1499`; emitted initialization/increment are `:1441–1442`.
- L4's `settle-counts` increment is exactly source `trigger-host.lykn:545–551` / emitted `:624–632`, and its wait predicate is source `:271–282` / emitted `:312–333`. The current finally listener records but does not count the terminal event at source `:527–534` / emitted `:597–603`. The L4 caller is source `:1723–1755` and emitted `:1768–1805` (line offsets differ); it waits on the after-request counter after the real pre-header abort.

For a future correction, use per-context terminal `finally:request` evidence for the aborted A2 and preserve the successful-response `after:request` evidence for A0 and B1. A0 and A2 are distinct A contexts, so each should contribute one final event; B1 contributes one. Keep the actual AbortError, absent response, restored resources before A2 retirement, and ordinal-bound retirement assertions. This is a source-derived correction proposal, not a tested result.

The source/emitted pins and bounded static-review status in the original receipt remain correct. No source, fixture, gate, server, or browser state changed for this addendum.
