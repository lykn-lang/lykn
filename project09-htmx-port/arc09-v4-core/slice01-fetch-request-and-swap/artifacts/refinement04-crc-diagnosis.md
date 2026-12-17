# Diagnosis-only follow-up — upstream-classic first GET, 58f9855c

This report supplements the prior independent readiness report; it does not rewrite it. Before the native run, CRC cleared only readiness to begin root's upstream-first specimen. That specimen now failed its fixture ACK gate. The candidate is not runtime-accepted. No product or upstream defect is inferred, and no fix was made.

## Reproduced provenance of the reported failure

I independently rebuilt the exact clean source commit `58f9855c15705562c218521ed1259896855e0fee` with the pinned source-built CLI. Local emitted `examples/htmx-v4/target/lykn/build/htmx-v4-example/observer.js` SHA-256 is `d4a03b2bd60848ae93cd356d70c610042fe6333ed0cbe96746b547999c2c6bb1`; it is byte-identical to the actual served observer at `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/lykn/arc09-s01/served-58f9855c/target/lykn/build/htmx-v4-example/observer.js` (`cmp` exit 0). Source SHA-256 remains `67b6c0881674d7e5e2eb0a654625d5208776a4eb840c8d9ce586848548e0f598`.

The actual upstream-classic browser receipt is `/private/tmp/lykn-p09-a09-s01-iab.YSTcdy/primary-upstream-classic-58f9855c-get-failure.md`, SHA-256 `838bb6a723901ed06d591fe18f20d6c67743e86508b4c701d055ad43f2d94633`; raw receipt JSON is `/private/tmp/lykn-p09-a09-s01-iab.YSTcdy/upstream-classic-58f-failure-receipts.json`, SHA-256 `8fffae9583a312b134b40dbad8caa686b8a1c492225e919eb7ed964441ea9d35`. Run `7c036118-db8c-4b24-b734-54cc95f03754` made one real GET, status/completion 200, rendered the expected selected response, and produced the exact ten expected ordered lifecycle events with strict ctx/request identity true. The final ACK was absent. The observed exception was `ReferenceError: phaseContract is not defined` at `/assets/observer.js:364:23` in `postAck`, called from emitted line575. The receipt contained one actual app entry and zero ACKs. The first specimen stopped; later actions and modes are unrun.

## Emitted lexical-scope diagnosis

In the exact generated observer, top-level `function expectedPath` starts at line75 but does not end until line319. The following helper declarations are emitted inside its body: `phaseCount` line136, `phaseSnapshot` line162, `phaseTrueCount` line179, `preventedCount` line208, `phaseContract` line234, and `witnessPasses` line285. Top-level `refSnapshot` begins at line320 and top-level `postAck` at line362.

The authored source boundary is [observer.lykn](/Users/oubiwann/Library/Application%20Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/examples/htmx-v4/fixture/observer.lykn:100): `expected-path` occupies lines100–117, and `phase-count` starts at119. The nesting in the actual emitted file shows that the form at the expected-path boundary remains open across subsequent helper definitions. This is authored fixture scope, not a Lykn compiler or product-runtime defect.

Consequently `postAck` line364 cannot resolve the nested `phaseContract`, matching the exact browser error. If evaluation continues, its next reference at line365, `witnessPasses`, is also outside the lexical scope. Inside `witnessPasses` the nested helpers would be mutually available, but that function itself is assigned to a local `result__gensym6` within `expectedPath` and is not exported from that scope.

For completeness, the other observer functions emitted at module scope are `appendTrace` (35), `failTerminal` (40), `controlFor` (47), `indicatorFor` (53), `requestKey` (59), `resultFor` (69), `expectedPath` (75), `refSnapshot` (320), `postAck` (362), `readReceipts` (394), `verifyDetachedSource` (403), `captureEvent` (424), `listenRuntime` (581), and `activateObserver` (593). Their ordinary module-level calls are lexically resolvable in this emitted build. Imported `boundedBodyText`/`boundedJsonBody` remain module imports. Their successful invocation is not otherwise claimed by the failed browser action.

## Additional reachable source/emission defects

1. `expectedPath`'s emitted body fails its declared `:string` return when called. At generated lines285–313 it creates `witnessPasses` as `result__gensym6`; lines315–318 check and return this function as though it were a string. Thus after repairing scope, `witnessPasses`' call to `expectedPath` at289 hits the generated string return-type error. Source boundary is the same `expected-path` form at lines100–117; its current emitted return path is not the visible nested selector result.
2. `witness-passes` declares `:returns :boolean` but the bare-parent case at source lines330–333 ends with `snapshot:bareDecoyText`. Emitted line308 retains that value as the final `&&` operand; lines309–312 enforce a boolean return with a strict `typeof` check. The real bare response contains a nonempty decoy element whose `textContent` is a string, so that case will reach the non-boolean return guard rather than return a boolean. The earlier undefined `phaseContract` prevents this later branch from being observed in the first GET.

These are source/emission diagnostics only. They were not repaired or synthetically executed.

## Call map

| Caller | Observer-owned callee(s) | Emitted status |
| --- | --- | --- |
| `captureEvent` | `requestKey`, `failTerminal`, `refSnapshot`, `appendTrace`, `postAck` | Module scope; resolvable |
| `postAck` | `phaseContract`, `witnessPasses`, `failTerminal` | First two are nested in `expectedPath` and unresolved; `failTerminal` resolves |
| `witnessPasses` | `phaseContract`, `expectedPath`, `phaseCount`, `phaseSnapshot`, `phaseTrueCount`, `preventedCount` | All helper names are within its nested `expectedPath` scope; `expectedPath`'s own return guard fails, and `witnessPasses` itself is not module-visible |
| `verifyDetachedSource` | `readReceipts`, `postAck`, `failTerminal` | Module scope; resolvable |
| `activateObserver` | `listenRuntime`, `failTerminal`, `boundedJsonBody` | Module/import scope; resolvable |
| `listenRuntime` | `captureEvent` | Module scope; resolvable |

## Limits

No browser action was performed by CRC. The root's preserved actual browser result is a failed observer ACK after a correctly rendered and observed upstream request/swap. This diagnosis supports a bounded fixture-authoring correction cycle; it does not support a product/runtime defect, candidate behavior pass, any subsequent mode result, RF closure, integration or publication.
