# Candidate-classic first-GET reconciliation — 4bcdf3c1

Root-operated native run `82dd1dec-70ae-49ee-9fa1-6d15b79899c1` on the fresh zero-ingress session47413. I did not operate the browser. Primary raw files:

- `/private/tmp/lykn-p09-a09-s01-native07.qH3FSJbX/candidate-classic-first-get.json`, SHA-256 `e36a84e9f5b8dcae24a044aa9403824158efb05b2b8420f4e3c5e3da3c07d6e2`.
- Headers at `/private/tmp/lykn-p09-a09-s01-native07.qH3FSJbX/candidate-classic-first-get.headers`, SHA-256 `88a353e2c4090ad51116ae254b5f52047da64df549ca2f133f749f6bee42d725`, HTTP200 JSON.

The JSON has one application entry, one completion and one ACK. Its entry is exactly one GET `/request/get`, run ID as above, query `?runId=82dd1dec-70ae-49ee-9fa1-6d15b79899c1&tag=a&tag=b&tag=c`, empty completion body, no content type, expected `Accept: text/html`, `HX-Request: true`, source `form#get-form`, target `div#get-result`, request type `partial`, probe `changed`; completion status is200. ACK sequence0 is `get-form`, `httpMatched:true`, global delta1, empty mismatch list. The ACK snapshot reports `phaseContract.ok:true` with the expected ten phases and no identity/phase failure; `sameCtx` and `sameRequest` are true, response status200 and status swapped, raw response body used, both control and indicator released, final indicator class reset, and selected result text is present.

The final JSON snapshot does not encode the full lifecycle trace or the earlier `bodyUsed:false` before-response sample; those details are in root's directly operated native observation. The snapshot is consistent with that reported ordered phase/formdata/body-boundary evidence. On that combined evidence, I cleared only the remaining cases on the same candidate-classic page. No all-mode acceptance or RF closure follows; subsequent modes still require their own fresh native evidence.
