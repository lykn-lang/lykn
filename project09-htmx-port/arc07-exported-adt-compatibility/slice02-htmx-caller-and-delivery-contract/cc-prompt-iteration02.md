# CC refinement 02 — return real fragment responses

Current assignment: Project09 Arc07 Slice02 refinement of iteration01 and the
initial prompt. Required-full: this prompt, original prompt, iteration01,
current plan and ledger. Execute the existing two-case upstream oracle after
this fixture repair; product work remains held. Luna 6/high dispatch and all
original scope/ownership/verification constraints remain unchanged.

## Reproduced finding and cause

Root's first actual in-app `/positive` run reached Ready and clicked once.
It observed requestCount 1, HTTP 500 in beforeOnLoad/beforeSwap/afterRequest/
afterOnLoad, shouldSwap false, original marker false, mutation marker true,
no swap/settle events and the unchanged initial target. The canceled page was
not clicked. Preserve this as a failed positive fixture run, not cancellation
evidence or a partial passing oracle.

Root inspected the actual compiled server and CDC inspected authored
`artifacts/fixtures/reference-server.lykn`. Both `/fragment-positive` and
`/fragment-cancelled` use a `block` that increments its cell then evaluates a
Response without returning it from the generated IIFE. Deno therefore gets
undefined and returns HTTP 500. This is fixture authoring, not an htmx or
compiler regression claim.

## Exact repair and fresh run

1. Before overwriting anything, preserve the failed source/generated observer
   and server bytes plus available stderr under an owned scratch
   `target/attempt01/` and retain their exact hashes. Record root's actual failed
   projection and the fact that canceled case was unrun. Do not fabricate a
   full JSON transcript if only the supplied fields were retained.
2. In each fragment route, explicitly return the Response from its block:
   increment the same counter, then `(return (new Response ...))`. A named
   response helper with an ordinary returned tail is an acceptable alternative
   preserving the same headers/body/counter behavior; explain any alternative.
   Keep the observer unchanged unless real evidence identifies another defect.
   Follow the existing Lykn expression/statement guidance without altering the
   protocol or event handling. Never hand-edit generated JavaScript.
3. Compile/check with the same accepted CLI/Deno and inspect the actual return
   in emitted code. Exercise real direct GETs of **both** fragment endpoints:
   require HTTP 200, expected HTML MIME and the original selected+decoy body.
   Inspect the actual Deno stderr. A syntax check alone is insufficient.
4. Stop the owned warm-up server, then start a fresh server/counter state for
   the browser rerun. Confirm counts are zero before handing it to root, and
   supply the new PID/session, URLs and exact served core/observer/server byte
   identities. Retain the failed and warm-up attempts separately. Do not mix
   their counters or traces with the clean actual browser observations.
5. Root performs fresh positive and canceled pages, one click each, as the
   original prompt specifies. Freeze sources and notify CDC for independent
   readiness review only after the repaired real preflight passes. Keep the
   server until reviewer release.

CC owns only Slice02 artifacts and fresh scratch target output; CDC owns plans,
ledger/status and Git. Preserve unrelated work and both prior prompts. No
Python execution is permitted. Helper/script/orchestration/validator/evidence/
JSON/command logic must use Lykn, never an alternative handwritten scripting
language. Native shell/CLI is direct invocation/simple filesystem lifecycle
only. No mocks, fake substrate, generated-output edits, Git identity edits,
safety bypass, remote mutation, product no-op/parity claim or Arc02 code.

Return actual commands/exits, source/runtime hashes, distinct failed/clean
observations and all remaining HC-03..05 dependency limits. This is the second
refinement; preserve the five-iteration limit and independent review boundary.
