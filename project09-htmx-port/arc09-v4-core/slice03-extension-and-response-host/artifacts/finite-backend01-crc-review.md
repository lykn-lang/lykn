# Finite backend protocol CRC review

Date: 2026-12-18

## Frozen inputs

- Lykn server source: `/private/tmp/lykn-p09-s03-cc/freeze-finite01/source/main.lykn`
- Server source SHA-256: `67b36a0bc16e37ade8bb4738a204aa128816b40f4b927fd5fc73bb488c94a5a2`
- Lykn protocol checker: `/private/tmp/lykn-p09-s03-cc/freeze-finite01/source/protocol-check.lykn`
- Checker source SHA-256: `2a0140207df08009048c31e73d9563aca16596983f199d823bb48be24548e8aa`
- Emitted server SHA-256: `e4eedb07c8a5678418195e3f7bc0013f59cd7ca20d9f563fee78841d369cbdcd`
- Emitted checker SHA-256: `f483666bb8fcbfcdbeea110b77708bafc474b34eb380692fe143d8aa14da9d79`
- Upstream baseline: `b3ad39a947fe6ee48dd5e9958959e24964dac430`; original `hx-sse.js` is `e5146b0ce7793f9ae53b36d1fae2ae9257f1b46c43a5cdaaa60cb55292c9ce39`.

## Review result

The frozen backend implements a real loopback Deno server and a real Fetch-based protocol checker. The checked positive request has exact POST route, run ID, body, `HX-Request`, `HX-Request-Type`, source, target, Accept, Content-Type, and probe-header predicates before it becomes application ingress. Each gate accepts only the exact run, finite kind, current next stage, POST method, and matching `X-Gate` value; accepted ACKs advance one stage and are receipted once. The positive checker reads real response-body frames in sequence, verifies `first`, the `hx:release` frame with empty `data:` and `id:`, `second`, and the empty `data:` frame, then reads actual EOF only after the final ACK.

Negative coverage exercises duplicate ACK, out-of-order ACK, wrong gate method, wrong gate header, wrong body, wrong application header, wrong application method, and an unknown-run ACK. The checker compares ingress counts before and after the negative batch. The real timeout control receives the first frame, leaves its next stage unacknowledged, observes the real reader rejection, and confirms the server state is `timedOut=true`, `failed=true`, and `closed=false`; the server log preserves the `missing gate ACK: first` rejection. This distinguishes timeout/error retirement from a clean EOF.

The captured protocol stdout is:

```json
{"ok":true,"positiveIngress":1,"negativeDelta":0,"orderedStages":["first","release","second","empty"],"invalidAckStatus":400,"timeout":{"id":"timeout","kind":"finite","stage":2,"nextStage":"first","acked":[],"cancelled":false,"closed":false,"timedOut":true,"failed":true,"errors":["missing-ack:first"]}}
```

I found no concrete backend predicate or emitted-code mismatch in this frozen batch. These receipts establish backend routing, frame ordering, ACK validation, negative no-ingress behavior, and the bounded timeout branch. They do not establish browser-generated request headers, extension-hook timing, DOM changes, or request-control restoration.

## Evidence limits to retain

- The 5000ms deadline is explicit in source and the real timeout branch fired, but the checker records no elapsed duration or wall-clock bound; it establishes timeout-path execution, not a measured five-second interval.
- The packet is scoped to one fresh server process with zero ingress at start, as shown by the archived run's `positiveIngress:1` after the single accepted request. Do not generalize the `ingress[0]` field lookup to nonempty baselines.
- The checker consumes and asserts actual stream frame bytes, but its stdout is a stage/state summary rather than a raw frame transcript. Keep the source literals, assertions, and run receipt together; do not claim a separately archived wire transcript.
- The protocol run does not exercise static asset reads (`Deno.readTextFile`) or browser module linkage. Those remain launch/browser readiness checks.
