# S06 iteration 01 candidate ESM native CRC

This is a bounded native acceptance for the candidate ESM connected non-body outerHTML case, not full S06 acceptance.

## Guard and stage

The corrected 32-entry manifest is `/private/tmp/lykn-p09-s06-candidate-cc01/root-tree-current.sha256`, SHA `21afb2e9a9b6aad2335ad75e985d3d2277b72acb96038414e0ed2cbc09f1e2eb`. Root's guard retained the exact cwd, PID 56944 and closed 13-file read grant; all 14 GETs returned 200 and the nine JavaScript bodies matched staged hashes. Materialized page SHA: `775727076cde106ea2683562cec1a97ccda7d8cc395d4e1b0a3959685aa477fb`. Before/after health and receipts are byte-identical zero/empty state.

## Native request and result

Root primary: `/private/tmp/lykn-p09-s06-candidate-cc01/terminal/root-native.md`, SHA `dae2ac9d7cb0344dc3361d75eb664a8aaada0b1cc6a786563e1ac1c28686b540`. Terminal full receipts SHA `4af44855942f78bb31a20047a4fce5e4cbae8b61437f45ca1db6d80dc6bc7761` reports one attempt/arrival and three accepted acknowledgements.

The actual request is GET `/response/status-reserved?runId=response-candidate-esm`, empty body, absent Content-Type, `Accept: text/html`, HX request `true`, request type `partial`, source `button#status-reserved`, target `div#reserved-target`, and exact run page current URL. Three actual 200 ACKs in order `after-request`, `finally`, `restored` echo run/case/nonce and sequence 0, 1, 2. Root's native observation records setup of registry/helper, one business click, removed original target, connected replacement with exact response text, unchanged `ctx.target`, connected source, swapped status, zero error/custom-handler counts, and restoration.

The retained trace `/private/tmp/lykn-p09-s06-candidate-cc01/terminal/browser-action-trace.jsonl` has SHA `10dd8e85e4632f2b2e9ffd8a7a8c788267d87b4ef15fd78b944ca15efd57f4e1`. It contains nine JSONL records: one native-control-click, five swap/request/restoration records, and three ACKs. Root primary's “nine lines” is accurate. An earlier CRC message provisionally misstated the count as ten; that was my counting error, not a discrepancy in the retained trace or Root record.

After capture, owned PID 56944 was interrupted; session 16098 returned exit 130 without further output. The listener was absent and the 32-entry manifest still verified. No extra HTTP action was made.

## Limits

This is one candidate ESM connected non-body outerHTML action with zero actual settle tasks. It does not establish classic behavior, detached-source fallback, other response cases, or full settlement parity. RF04 retains the zero-settle difference: upstream awaits an undefined value for a microtask boundary when settle tasks exist and delay is falsy/zero; the reviewed helper omits that await. No full S06 or Arc09 closure is claimed.
