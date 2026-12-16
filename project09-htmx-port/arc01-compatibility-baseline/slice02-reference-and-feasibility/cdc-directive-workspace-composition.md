# CDC composition intake clarification

Issued 2026-12-16. This clarifies the existing
[composition prompt](cc-prompt-workspace-composition.md), not a new refinement,
source change or weaker gate. Same approved author/reviewer and ownership.

The exact earlier V4 consumer inputs are in
`/private/tmp/lykn-p09-v4-s02-cc.20261216`, freshly checked by CDC:

| Relative input | SHA-256 |
| --- | --- |
| consumer-good/none.lykn | 63e225165b719deecc702ef30f359c244a0ad5261d897777bff17769b0b1c4bd |
| consumer-good/root.lykn | 775bda3aa1d34f8b3c057ad21c2ec9d819536e0ca392a457eb97cef8408fa79c |
| consumer-good/root-sse.lykn | 01e11d1a8480446bca728f22c94820c936af24c9304d3832e8a3c23e28b1fa05 |
| consumer-good/deno.json | 28992cd9fe00b67f27457278728a1570cf980e55aae9ff4b757e89e5b16639c3 |
| consumer-broken/main.lykn | 85caf3c7a0cbe6c757d8fbd1171c95e78c6f5c18cc6fe0d5cf206e681a3baa33 |
| consumer-broken/deno.json | 87be6b3c20209272e7caa6b79c6e271c5953c6a8e6cbd99ceedc7c6e038af4d0 |

Good configuration already maps `./target/packages/htmx-feasibility`; broken
configuration already maps `./target/packages/htmx-broken-sibling-control`.
No rename or configuration adaptation is required. Copy only these source/config
files. The actual broken source is `source-broken/project.json` and
`source-broken/lib/htmx-broken-sibling-control/{mod.lykn,deno.json}` in the same
V4 root; compile/build/dist afresh, never copy old generated output.

Earlier independently reproduced declaration/checkJs consumer inputs are in
CRC scratch `consumer-probe/consumer-good/` under
`/private/tmp/lykn-p09-v4-s02-crc.20261216`, including `checkjs.deno.json` and
`bad-call.lykn`. Preserve exact byte applicability and narrow inference limits.
Canonical `artifacts/fixtures/consumer/` with core/both names is historical V2;
it is not the current V4 input. The prior prompt's unspecified earlier evidence
home caused intake ambiguity, now resolved without inventing a new consumer.
The final packet must retain all these source/config bytes for durable replay,
not depend only on an old temporary directory or a path assertion.

All authored helper/script/orchestration/validator/evidence/JSON/command logic
remains surface Lykn; no Python execution or parity exception, handwritten
JS/TS/Node, shell helpers/loops, mocks, installs, generated edits, bypass flags,
source repair/integration/push/publication or Arc09. Frozen B/C failures remain
open. Raw real command evidence and independent reproduction are still required.
