# Iteration02: target-error payload correction

Independent reviewer inspected exact provisional source
`62c534d0848b6582bbdd91525fab2465ca4fe9d2` and found DL-04 missing the own
`detail.error` field. Pinned upstream fa978b24 request target-miss path invokes
`triggerErrorEvent` at4342; its helper at3109 merges
`{error: 'htmx:targetError'}` with the detail before dispatch. The candidate only
supplies target, while trigger-event adds elt. This is an actual payload gap,
not a package/compiler failure. Preserve the original finding and provisional
62c build/dist/consumer/root Make results at their original identity.

Read this complete directive before the repair; retain its concise readback in
`artifacts/reproduction.md`. All original allowlists/authority/tool pins apply.
At the actual request target-miss branch, include own `error` value
`htmx:targetError` alongside the existing actual selector target and elt.
Extend the passive Lykn fixture's primitive target-error projection to record
that exact string, own/member presence, target selector and event/detail elt.
Native local and inherited missing-target cases must show the expected error
payload, unchanged DOM and zero business requests. A new private helper is
optional; no public or fixture-only API is required.

Full shared `htmx:error` dispatch, logging/error propagation and extension
callbacks remain explicitly open under the arc's lifecycle/API increments.
Do not imply full error-family parity from the scoped targetError detail fix.
The final slice record must retain this limitation and ownership.

The separately communicated pre-freeze implementation simplifications may be
batched: root verified surface `(| value 0)` emits native signed int32; owned
changed-node array can push; default disabled predicate can use native Element
closest. They preserve the binding contract. Record the actual delta to62.
Final exact gates and generated package/served hashes need the resulting SHA.
Source/native checks already executed against62 remain provisional; independent
reviewer determines unaffected retention, not CC alone.

Continue real startup/process fixture work in parallel. Initial actual ESM DCL
and late complete import remain separate; empty action presence must reach
current-URL normalization before a string guard. No served-byte mutation during
root's frozen native batch. No broad corpus rerun before a candidate exists.

All authored helper/script/orchestration/validator/evidence-processing/JSON/
command-construction logic must be Lykn; shell/CLI only direct invocation and
simple lifecycle. No Python execution is permitted and no temporary exception
exists. No mocks, fake substrate, second behavior engine or exploit proof.
Local explicit-path commits need both required trailers; no Git identity change,
merge/rebase/push/release or unrelated edits. Source remains CC-owned, plans/
prompts CDC-owned, acceptance independent. Keep iteration numbering and budget.
