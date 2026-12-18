# S2 candidate regression: Lykn inspection addendum

This addendum supplements the immutable CRC reconciliation at
`/private/tmp/s2-candidate-regression-crc-reconciliation.md` (SHA-256
`85f7dfe2d3ff3e66699981f7760947aef906c26a002872446f18c1720640cb3b`) and the
method record at `/private/tmp/s2-candidate-regression-crc-method-addendum.md`
(SHA-256 `950f600c5f2fc52441432a2b038debc20a4ac77dd835060c554ecbc6bb145ed6`).
Those records remain unchanged. The method record's earlier jq inspection
incident is retained as provenance; this targeted Lykn reader supplies the
structured semantic verification that the earlier manual/jq projections did
not establish.

## Inputs and exact commands

The reader at
`/private/tmp/lykn-p09-s03-s2-inspection-crc/inspect-s2.lykn` (SHA-256
`1a92ddf3df8678c9231de6d2e7f7b9e918b03040410c75d42ff9060ebfdde5f7`)
parses exactly these eight retained files with `JSON.parse` through Lykn's
`Deno:readTextFileSync`:

| Mode | File | SHA-256 |
| --- | --- | --- |
| ESM | `default-full.json` | `665bd06b8369aad4f0cefa3de3c4a2ac1cf72af715c99014d6ffd88c8810ec01` |
| ESM | `default-count.json` | `cfe677a09a28469ee7ab35ecd4e51e5bdf9ae1ad78ea8fa73d93502293751f0d` |
| ESM | `final-append-full.json` | `b3760173c3b80173b923676e817aaefc9e23968a9d900ee87dd2d1a76cf63943` |
| ESM | `final-append-count.json` | `012f80caeb380b266968c3e8a99b91c3bc6e7f2b815c07abb0afb0694c0fed75` |
| Classic | `default-full.json` | `c557c3220e7f517a68d8af160f3fc107c8d3edb3e7ff9219bd2c5cf9739413fb` |
| Classic | `default-count.json` | `f415b2b5d5738bb4b927137d8657f7b91e3117ac8c9167ba5b603594d2398b51` |
| Classic | `final-append-full.json` | `79f24f1ce30a0fe091167c8e6aae12208b0160fa1f3e88ccf5fd6c13cf64adba` |
| Classic | `final-append-count.json` | `c7f42d1bef670ae19ee79148a0decadeb46ad4b672a0ad7125ffc7f1e5fba697` |

The explicit local Deno config is `{}` at
`/private/tmp/lykn-p09-s03-s2-inspection-crc/deno.json` (SHA-256
`ca3d163bab055381827226140568f3bef7eaac187cebd76878e0b63e9e442356`). No
imports or dependency resolution are used. The pinned compiler is
`/private/tmp/lykn-p09-s03-cdc.caBBlG/lykn` (SHA-256
`ea355b0557b1b6135b64d91caa5314688d0dc8e0d9d5cbe525d500ab279914d5`); the
pinned Deno executable is
`/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno` (SHA-256
`b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`, version
2.9.6).

All commands ran with working directory
`/private/tmp/lykn-p09-s03-s2-inspection-crc`:

```text
/private/tmp/lykn-p09-s03-cdc.caBBlG/lykn check inspect-s2.lykn > check-final.stdout 2> check-final.stderr
/private/tmp/lykn-p09-s03-cdc.caBBlG/lykn compile inspect-s2.lykn -o target/inspect-s2.js > compile-final.stdout 2> compile-final.stderr
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --config deno.json --lock=inspection.lock --allow-read=/private/tmp/lykn-p09-s03-cdc.caBBlG/s2-regression-candidate-esm/default-full.json,/private/tmp/lykn-p09-s03-cdc.caBBlG/s2-regression-candidate-esm/default-count.json,/private/tmp/lykn-p09-s03-cdc.caBBlG/s2-regression-candidate-esm/final-append-full.json,/private/tmp/lykn-p09-s03-cdc.caBBlG/s2-regression-candidate-esm/final-append-count.json,/private/tmp/lykn-p09-s03-cdc.caBBlG/s2-regression-candidate-classic/default-full.json,/private/tmp/lykn-p09-s03-cdc.caBBlG/s2-regression-candidate-classic/default-count.json,/private/tmp/lykn-p09-s03-cdc.caBBlG/s2-regression-candidate-classic/final-append-full.json,/private/tmp/lykn-p09-s03-cdc.caBBlG/s2-regression-candidate-classic/final-append-count.json target/inspect-s2.js > run-final.stdout 2> run-final.stderr
```

Check and compile exited 0. Check reported `inspect-s2.lykn: ok (23 top-level
expressions)`. Compile exited 0 with two unused-binding warnings (`validate-mode`
and `count-by-delta`); emitted `target/inspect-s2.js` SHA-256
`833da8bbe36df1746be33f7b49466f3a4175cc5e998b0856b1688da486043750`. Deno run
exited 0 with empty stderr and printed 132 lines / 12,291 bytes to
`run-final.stdout` (SHA-256
`4c6a373b85d75e2fe0c919663baf941ab783a2a55968bdf0b5f803ed61784b85`). The
explicit `--lock=inspection.lock` path did not materialize a lockfile because
this reader has no imports or dependencies; no synthetic lock was created and
`--no-lock` was not used. Final check/compile/run logs are preserved beside the
source. Intermediate failed path, permission, and schema assertion attempts
also remain there, including `run.stderr`, `run02.stderr`, and `run03.stderr`.

## Structured assertions and result

For both modes the Lykn source asserted:

- Full/default and count/default run IDs agree; full/final and count/final run
  IDs agree; the count payload's `applicationEntryCount` equals its full
  receipt counterpart.
- Default profile/cutoff/settled values are `default`, `0`, `30`; final values
  are `append-order`, `32`, `33`. Full receipt entry/completion counts are 30
  default and 33 final; ACK counts are 39 and 43. Every ACK sequence is
  contiguous from 0; entry and completion sequences are contiguous from 1.
- Each ACK has `httpMatched === true`, an empty `mismatches` array,
  `snapshot.observerChecks === true`, `snapshot.phaseContract.ok === true`,
  and `globalDeltaCount` exactly 0 or 1. Delta totals are 9 zero / 30 one in
  default and 10 zero / 33 one in final. Held partial receipt objects are
  empty.
- Default arrays are exact prefixes of final arrays for ACKs, entries, and
  completions. ACK and entry groups are default 39/30, prefix 2/1,
  no-inheritance 1/1, append 1/1. Completion records have no `runId` field;
  their sequence is joined to the entry sequence to derive those same
  completion group totals (30, 1, 1, 1). This is the retained server schema,
  rather than a completion run-ID assertion.
- Prefix ACKs are exactly two and identify `htmx@finally@request`, target
  `prefix-meta-result`; the prefix detached ACK is sequence 40 with
  before/after entry counts 31/31 and delta 0. In the default profile, its
  detached ACK is sequence 38 with counts 30/30 and delta 0. These are two
  separate profile snapshots, not conflicting counts.
- No-inheritance query is exactly `?runId=<id>&child=second`, `X-Append` is
  `child`, and `X-Parent` is absent. Append-order query is exactly
  `?runId=<id>&parent=first&child=second`, `X-Append` is `child`, and
  `X-Parent` is `present`.
- Multipart completion sequences 6 and 7 each report status 200, two files,
  `s2-binary.bin` (`application/octet-stream`, size 4, bytes
  `[0,195,169,255]`) and `s2-repeat.txt` (`text/plain`, size 2, bytes
  `[111,107]`) in both modes.
- Status completion sequences 26 and 27 are HTTP 418 and 204. Both
  completion `.body` values are empty: that field is the recorded **request
  body**. The 418 ACK snapshot records response status 418 and rendered text
  `actual-status-418-body`; the 204 ACK records response status 204 and an
  unchanged target.

The reader validates these fields and prints all 43 ACK rows for each final
mode plus profile, completion-group, multipart and status rows. I inspected the
complete emitted output, not a truncated projection. This is semantic
inspection of the eight preserved JSON receipts; it does not repeat or replace
the original browser interactions, server implementation, or S2 acceptance
decision.

## Correction to the earlier reconciliation

The earlier reconciliation described the 418 completion body as
`actual-status-418-body`. That was a field attribution error. The server stores
the incoming request body in completion `.body`, and this 418 control is a GET
with an empty request body. The literal `actual-status-418-body` is rendered
response text in the browser ACK snapshot's `statusTargetText`, not the
completion's request-body field. The earlier report remains byte-preserved;
this addendum corrects its interpretation.
