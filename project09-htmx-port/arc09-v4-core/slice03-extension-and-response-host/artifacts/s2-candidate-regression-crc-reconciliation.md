# S2 candidate regression CRC reconciliation

Date: 2026-12-18. CRC read-only reconciliation of root's primary in-app record with the exact retained server receipts and guard records. No browser action, source edit, rebuild, test run, or artifact mutation by CRC.

## Exact applicability

The two candidate runs used current S03 source committed as `af8012d6d7400c8b18eb999a21af94732ae58549`, runtime source SHA256 `a445de4b05c0b2f6d7b36970592b76fe9bf00ee8276dd7154a06803568b2ac69`, emission SHA256 `4777917fadba289862dfe693e1b70c9467cd2830acde552508a9211167fbb7ad`. The old S2 fixture and emitted server were not edited or rebuilt; CRC recursive comparison was empty against both retained S2 frozen-candidate-01 and current `examples/htmx-v4/fixture`. Upstream ESM/classic hashes match accepted S2 manifest. ESM and classic candidate module/bundle assets were checked by separate CRC GET-only guards at their respective fresh-zero processes; see `/private/tmp/s2-regression-esm-crc-guard.md` (SHA `dafc7cd508b20530ae636a605681df703a2f6088443d061b040a9b0e5a8197b7`) and `/private/tmp/s2-regression-classic-crc-guard.md` (SHA `0346d5aa7ffb455f95137503f75953643a16a4be273f48e53cc1090bdde8c013`). The ESM server guard retained one default-sandbox connection-refused transport attempt and one invalid bare `/` 400; its escalated page/asset/count guard then passed with zero application ingress. Classic guard was fresh and passed directly under narrow loopback escalation.

Root's primary UI evidence is `/private/tmp/lykn-p09-s03-cdc.caBBlG/s2-regression-iab-primary.md`, SHA `6a98515df13c1ecc43acfcb863b4bfc1294ebd776ed98c9d1457cfe1f6228aee`. It records four actual pages per mode: default plus prefix-meta, no-inheritance and append-order, with a 41-action default sequence plus three profile controls per mode; every row visibly acknowledged expected mode/ID and exact HTTP oracle. Browser console captures were empty. Root's UI/tab observations and the raw files are distinct sources; the late cumulative receipt is not treated as an intermediate profile snapshot.

## Raw server reconciliation

CRC directly read the default and final raw/count pairs and recomputed their SHA256 hashes. Exact server summary:

| Mode | Cutoff | Run / profile | Entries | Completions | ACKs | ACKs with wrong match/observer/phase or mismatches | Global delta 1 / 0 |
|---|---|---|---:|---:|---:|---:|---:|
| candidate ESM | default | `b909c202-b3be-43a2-b148-46a5af9f85b0` | 30 | 30 | 39 | 0 | 30 / 9 |
| candidate ESM | final append | `d1192dde-27e8-45bb-9699-714663746f8a` | 33 | 33 | 43 | 0 | 33 / 10 |
| candidate classic | default | `b5dbba41-e066-4f5d-a627-773da0a85f40` | 30 | 30 | 39 | 0 | 30 / 9 |
| candidate classic | final append | `8a6d5c00-9e8e-4c4a-a496-2f1a9bc5fd39` | 33 | 33 | 43 | 0 | 33 / 10 |

Every raw ACK has `httpMatched:true`, an empty `mismatches` array, `observerChecks:true`, and `phaseContract.ok:true`. The default→final append raw run groups show the default's 39 ACKs/30 requests, prefix's two ACKs/one request, no-inheritance's one/one, and append's one/one. Each final total reaches 43 ACKs and 33 entries/completions. The additional detached-source checks are zero-delta acknowledgements; do not add them to the 44 case denominator. The exact profile request receipts match the browser record: prefix uses the `htmx@finally@request` wire event and actual `prefix-meta-result` target; no-inheritance sends child only; append query is `parent=first&child=second`, `X-Append: child`, `X-Parent: present`.

The raw default pairs are:

- ESM full 152,964 bytes, SHA256 `665bd06b8369aad4f0cefa3de3c4a2ac1cf72af715c99014d6ffd88c8810ec01`; compact 75 bytes, `cfe677a09a28469ee7ab35ecd4e51e5bdf9ae1ad78ea8fa73d93502293751f0d`.
- Classic full 153,364 bytes, `c557c3220e7f517a68d8af160f3fc107c8d3edb3e7ff9219bd2c5cf9739413fb`; compact 75 bytes, `f415b2b5d5738bb4b927137d8657f7b91e3117ac8c9167ba5b603594d2398b51`.

Final append pairs are:

- ESM full 167,191 bytes, `b3760173c3b80173b923676e817aaefc9e23968a9d900ee87dd2d1a76cf63943`; compact 75 bytes, `012f80caeb380b266968c3e8a99b91c3bc6e7f2b815c07abb0afb0694c0fed75`.
- Classic full 167,631 bytes, `79f24f1ce30a0fe091167c8e6aae12208b0160fa1f3e88ccf5fd6c13cf64adba`; compact 75 bytes, `c7f42d1bef670ae19ee79148a0decadeb46ad4b672a0ad7125ffc7f1e5fba697`.

Content fields corroborate representative controls without replacing the root's per-row transcript: both modes sent two real multipart files with bytes `[0,195,169,255]` (`s2-binary.bin`) and `[111,107]` (`s2-repeat.txt`) in each multipart branch; server completions were actual 418 with body `actual-status-418-body` and 204 with empty body. The final profile sequence added one request at each of page cutoffs 30→31→32→33; actual final raw state shows zero mismatches across all 43 acknowledgements. The full source IDs/deltas and per-run profile source/query/header details were inspected directly in both final raw files.

## Owner and evidence limits

I accept the bounded claim that the required S2 **candidate-only 44-row browser matrix** passed in both candidate modes on the exact S03 runtime and unchanged S2 fixture, corroborated by root's primary UI record plus independent raw server oracle and CRC fresh asset/zero guards. The 44 means the assigned 41 default actions (including two setup actions) plus three profile controls; the detached zero-delta probes are additional checks. The upstream ESM/classic baseline remains the earlier accepted run and is applicable only through exact unchanged fixture/upstream inputs.

This is not 356 case IDs executed, not all 1,846 census declarations, not a full package/API/extension matrix, and not evidence for the new S03 registry/cleanup/header/status/custom-swap/cancel/rejection controls. Those obligations and RF01–RF08 remain open pending their own evidence and CRC/CDC dispositions. No Arc04 persistent SSE entrance, parser, reconnect, cursor or transport-segmentation claim follows from S2.
