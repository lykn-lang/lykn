# Initial native HTTP fixture checkpoint

2026-12-17. Producer: auxiliary implementation context
`/root/htmx_v4_cdc/v4_a09_s02_fixture_cc`, explicitly GPT-6 Luna/high.
CDC archived the retained bytes and independently checked their hashes and
manifest; this is not an independent protocol rerun or a CRC verdict.

## Scope and retained bytes

[Archive](fixture-checkpoint01.tar.gz), SHA-256
`c85308fe4419f402b34176efc853b58e2c3a3d3059cca7063828b95c9369dce3`.
Native `tar` created it from the owned scratch; canonical copy `cmp` exited0.
It retains:

- `frozen-9control/`: corrected six fixture sources, two standalone configs,
  four unchanged Git4bc mode entries and eight emitted JS files. Its20-entry
  relative manifest was checked with native `shasum -a 256 -c`; all20 were OK.
  The manifest SHA is
  `8044a2af20c98e48b253ec25442ff6a4eaf9b7a00954ba310fe967d964f4128d`.
- `frozen-9control/logs/`: repaired actual stdout, empty stderr and raw server
  JSON. These three logs are outside that20-file manifest; hashes are below.
- `logs/failure-{main,observer,protocol-check,receipt-reader}.js` and
  `logs/protocol-receipts.json`: the first failed emitted chain and raw receipt.

The exact failed source was edited before capture and is unavailable. There is
no reconstructed substitute or complete first-attempt source inventory. The
old native command output is in contributor tool records; no complete raw
first-run stdout/stderr log is asserted here.

## Observations and correction

The first nine-control real protocol run passed eight controls but accepted
the wrong `X-Probe` negative with HTTP200. The scratch multipart insertion had
misplaced the independent probe comparison in the authored form topology.
The helper compared pristine Git4bc source/emission and corrected its initial
attribution: this is a new scratch regression, not an established Slice01
oracle defect. The actual first emitted main file is retained, SHA
`e674dfd137a5726963f92b91ab6150d8800b8e9ec19260fdcf0a62f417d51e6b`;
first raw JSON SHA
`c7c61fc6a493598164db2c0073cc8df307aaaab5d65d9f88b6ef39fb63ee796f`.

The repaired native run exited0 and printed `PROTOCOL CHECK PASS: 9 literal
controls`. Four positives were GET, POST, actual binary multipart and no global
ingress for cancellation. Five independent negatives were wrong method, extra
query value, wrong body field, wrong X-Probe and unknown global application
ingress despite an absent runId. The negative ACKs returned409 with explicit
mismatches. This exercises the server-owned HTTP oracle with native Fetch;
the protocol client is not htmx and its zero-ingress case does not prove an
actual browser cancellation.

The real multipart response receipt contains the received Content-Type boundary
and two repeated-name native File values parsed from exactly received bytes,
with literal name/type/size/byte checks. This proves this native HTTP exchange,
not browser FormData collection, an OS picker, or a held-reader timeout branch.

| Retained repaired item | SHA-256 |
| --- | --- |
| stdout | `9da185fd164f58843c504b4e474802b214cda0a93ec839dccb8f61b134c6b80c` |
| empty stderr | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| raw JSON,12301 bytes | `539e102bd100bb5e7323b7c15d553bd23dafc9d3196f5b1bd1f673e2e0e8e7f4` |
| emitted main.js | `5cab8ba6aa8a2d0d4030816959fd5d2cccf26b34dafbd7bee1d0f3411342a3b4` |
| emitted protocol-check.js | `0589663aec380fc9e3dda41b03b9b601cb34e858b0271618993bd411f128c715` |
| emitted receipt-reader.js | `753cdb4c85f021de966e837d71ed32d05445df08d61b8e92135c9fdfe55bdc31` |
| emitted observer.js | `c84f888f10a138fa988d8b3c933044ca8d0d561b6221132402384bb3978580f3` |

## Native invocation and limits

Working directory was the helper's owned scratch
`proposal/examples/htmx-v4`; actual absolute scratch locator was
`/private/tmp/lykn-p09-s02-fixture.jIcyBD`. Pinned source-built Lykn0.6.0
and Deno2.9.6 were selected with PATH
`/private/tmp/lykn-p09-s01-tools.ehSZ5Z:/Users/oubiwann/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin`
and `DENO_DIR=/private/tmp/lykn-p09-s02-fixture.jIcyBD/deno-cache`.
The contributor confirmed the executable was the absolute source-built binary
below, not a PATH-resolved `lykn`; its verified version was0.6.0 and SHA
`ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`.
The contributor confirmed these actual commands:

```text
"/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn" run --allow-net=127.0.0.1:8139 --allow-read=/private/tmp/lykn-p09-s02-fixture.jIcyBD fixture/protocol-check.lykn
"/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/release/lykn" run --allow-net=127.0.0.1:8139 --allow-read=/private/tmp/lykn-p09-s02-fixture.jIcyBD fixture/main.lykn 8139 '' '' ''
```

The second command is the real server on the CDC's narrow native-only loopback
lease; it precedes the checker in execution. Repaired server session27796
reported `Listening on http://127.0.0.1:8139/`. The checker returned0, receipt
capture returned HTTP200, and the server was stopped with Ctrl-C/exit130.
Initial server session36144 used the same argv/env/cwd; the initial checker
exited1. Its stdout/stderr remain in the native tool transcript rather than
separate complete raw files.
Contributor reports port8139 free; CDC observed it free before the initial
lease. There was no browser action or product runtime on this server, and no
candidate package path was supplied. Initial focused CLI check/lint/build
results were contributor-reported clean; this receipt does not invent their
missing complete raw argv/log records.

All eight RF rows remain open. Further source edits require fresh applicability
and the normal complete candidate/gates/independent review. Root retains sole
IAB ownership; the broader required S2 controls and real held-reader cleanup
remain in progress. These bytes are the initial implementation checkpoint, not
the final browser fixture or a new htmx implementation.
