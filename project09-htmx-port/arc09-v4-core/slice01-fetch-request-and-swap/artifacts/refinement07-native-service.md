# Native matrix and owned server lifecycle

2026-12-17, CDC operational record. Root exclusively operated visible IAB.
No authored JS/browser automation fixture, synthetic event, mock Fetch/DOM or
alternate htmx was used. Surface-Lykn fixture compiled by the pinned source-built
CLI served actual staged candidate assets and exact b3ad39a upstream dist.

Current source4bcdf3c1daac66335659d953bbf94ebe75fd31c8, source tree
19f808b34f45f70e72ef5d8dde6024c969345401; actual compiler0.6.0 SHA-256
ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5,
built from c1b83f6447b218b747432f16ab1e0fb44c5e91d0. Deno2.9.6 SHA-256
b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71.
Frozen copy is the named source home's target/lykn/arc09-s01/served-4bcdf3c1;
[manifest](refinement07-served-manifest.sha256) SHA-256
e24f5119395ab0243d9b84dd591320b828b83c3f4a149fd50621792732f370a5.
Sixteen content files plus manifest. Only runtime/classic differ from41bd;
upstream-classic's actually used inputs are unchanged, as CRC verified.

## Actual native specimens

Each row used one fresh page,18 intended actions once, actual final ACK17/15,
14 application entries/completions and17 ACKs0–16; two cancel controls and the
detached-source check had zero application ingress. Process-twice was a marker,
not an ACK. Root observed143 phases,117 ctx-bearing strict-reference witnesses
and15 request-finally events per mode. Raw JSON retains literal HTTP receipts,
final snapshots/phase contracts and cleanup; it does not serialize the full
lifecycle trace or unread-before-response boundary. Those remain primary native
observations. No timing-parity or other browser-engine claim is inferred.

| Mode | Actual IAB/run | Primary | Raw receipt | Execution applicability |
| --- | --- | --- | --- | --- |
| Upstream classic | tab152, f68de670-3657-42d9-b65f-099ad54e7435 | [primary](refinement06-upstream-classic-primary.md) | [JSON](refinement06-upstream-classic-receipts.json) | Retained41bd calibration, all used bytes unchanged |
| Candidate classic | tab156,82dd1dec-70ae-49ee-9fa1-6d15b79899c1 | [primary](refinement07-candidate-classic-primary.md) | [JSON](refinement07-candidate-classic-final.json) | Actual4bc Deno classic, first GET separately archived/reconciled then remaining actions; no repeat |
| Upstream ESM | tab158,ac822968-efa2-4543-a66c-ba366f336808 | [primary](refinement07-upstream-esm-primary.md) | [JSON](refinement07-upstream-esm-final.json) | Actual4bc frozen upstream/observer/server bytes |
| Candidate ESM | tab160,38dfd4a3-6536-42bf-8b18-e044a107115b | [primary](refinement07-candidate-esm-primary.md) | [JSON](refinement07-candidate-esm-final.json) | Actual staged public ESM/dependencies at4bc |

Candidate-classic raw SHA-256c54f4caf9573a5b179e92b2872b50f466b2daf396b59f903ddfb96b34d9c76e3;
upstream-ESM99c68abe606bd487aab675d2d5ad3db72f248edcca976d36a39d4bebc85884b1;
candidate-ESMa3ff65123992d992abfada903140bb78bbb7f08a55fb6b9b35b58e414e14b5ab.
Primaries respectively9ea8ad0962f9440667195d32b64c93a0317ead169c15a3556923d484eb994cb3,
2aaf3d0f9efdbbc8c8ac1ff93d890c35cb79f502400efa679c730e128db25c85,
7815018c0bb9c16687798dc9c504398821121cec5a48cf84aac5f9a4f0edf34f.

Full matrix: five verbs, action/method alias, default-off versus explicit
target/select inheritance/direct override/data-hx, live config mutation/reference
continuity and response consumption, both cancellation stages, actual418 error
swap then204 unchanged target, repeated process idempotence, inserted native
control and removed-source cleanup. Selected inherited response is full, the
other13 wire actions partial. Root compared the candidate-ESM normalized14-row
method/path/query/status/body/type/probe matrix with upstream-ESM: equal.
All case ACK/HTTP and phase contracts were true; settled controls/indicator and
outside sibling/DOM observations passed. Primaries record actual browser
UA/visibility/console. No extra controls, reloads or retries in accepted modes.

## Native recipe, external state and shutdown

Native Deno process cwd was always the exact frozen root. Actual invocation
shape (mode-specific literal external paths, not a new wrapper):

```text
env DENO_DIR=/private/tmp/lykn-p09-a09-s01-native07.qH3FSJbX/<mode>-cache /private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --lock=/private/tmp/lykn-p09-a09-s01-native07.qH3FSJbX/<mode>.lock --allow-net=127.0.0.1:8139 --allow-read=<absolute frozen root> ./target/lykn/build/htmx-v4-example/main.js 8139 ./upstream/dist ./target/lykn/dist/htmx ./target/lykn/arc09-s01/htmx-classic.js
```

Owned external roots were candidate-classic02, upstream-esm and candidate-esm;
logs were redirected to their corresponding *-server.log under that owned
scratch. No cache/lock/log/output was inside the served copy. First preflight's
candidate-classic process37205 was preserved/stopped before native use after
three wrong URLs; [execution record](refinement07-execution.md) retains that
failed zero baseline, sandboxcurl7 and corrected fresh process. It is not an
accepted browser specimen or evidence of a product defect.

Accepted native sessions47413(candidate classic),7119(upstream ESM) and42478
(candidate ESM) each had known-route200/zero metadata baseline before release,
and metadata-only final receipts GET after root finished. Actual archival curl
exits0; headers200 JSON. Each was stopped once by owner Ctrl-C, actual tool
exit130; following lsof8139 exited1/no listener. After every shutdown all16 hashes
passed. Raw rg file-order comparison after classic initially exited1 solely
because index.html moved in enumeration order; preserved raw lists sorted with
native sort compare equal. Subsequent sorted inventory comparisons also exit0,
same17 files. No frozen bytes were repaired, reset or regenerated during runs.

Final browser work is complete; no process on8139 remains. Source integration,
publication and other arcs are unrun. All acceptance rests on the final CRC row
disposition, not this operational summary or the doer's attestation.
