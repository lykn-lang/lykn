# Slice03 B final5 `.express` / `.value` audit

Date: 2026-12-18. Read-only diagnosis of the actual final5 B failure. Frozen
assigned source remains clean at commit `8a9126a62034cfd6aa81215bec5a78d1c769ce97`,
tree `cf2345c1babeedeaf77d83dc0b9e35d9bbcee844`. Exact host source
`examples/htmx-v4-host/fixture/response-host.lykn` SHA-256
`c5bf1197b81e630ad48b59ad62bc8e2c275a7ec2bbb7ca8b1ec5455a1454dfe6`; normal
emission `examples/htmx-v4-host/target/lykn/build/htmx-v4-host/response-host.js`
SHA-256 `c48f39f753b07b1afec1cc31acf7d89e7bc02dbbd01cb95d0e90f63a41eacfa9`.
No source/output was edited, and no server, protocol, browser or test was run.

## Exhaustive static population

Direct `rg` inspection counted63 `(express …)` call sites in the frozen Lykn
host and119 `.value` property accesses in the complete851-line ordinary emitted
host. Every `express` receiver was checked against its `bind` source and every
emitted `.value` name against the source's `cell` bindings. Sixty-one
`express` receivers are cell-backed. The other two are plain text snapshots:

| Source binding | Source use | Emitted use | Binding type/result |
| --- | --- | --- | --- |
| `completed-sentinel-text` | `response-host.lykn:82`, consumed at `:485` | `response-host.js:498`, `completedSentinelText.value` | Bound directly to `completed-sentinel.textContent`; it is a string, not a Lykn cell. Its `.value` is `undefined`. |
| `detached-sentinel-text` | `response-host.lykn:84`, consumed at `:495` | `response-host.js:508`, `detachedSentinelText.value` | Bound directly to `detached-sentinel.textContent`; it is a string, not a Lykn cell. Its `.value` is `undefined`. |

Thus117 of119 emitted `.value` accesses correspond to actual cell/native-state
wrappers, and the remaining two are the mismatch above. The `header-sentinel-text`
snapshot at source86 is also a plain string, but its comparison at source406
correctly uses it directly and emitted JS has no `.value` dereference there.
No other `.express`/`.value` mismatch was found in the complete host output.

The actual completed guard compares the sentinel text to
`(express completed-sentinel-text)` at source485. Normal emission reads
`completedSentinelText.value` at JS498, which is `undefined`; the existing
nonempty text therefore makes the `or` condition true and throws the observed
`completed-status guard changed context/DOM or lost its independent trigger`.
This is consistent with the root's actual first-native failure after the
completed JSON trigger had reached its sentinel. It is fixture/oracle failure,
not a product-runtime or upstream failure.

The same exact type mismatch is present in the still-unrun detached guard:
source495 / emitted JS508 compares the surviving sentinel text to
`detachedSentinelText.value`. If reached, it will likewise compare a string to
`undefined` and fail. It is a statically confirmed related failure, not a
second native observation.

## Preserved actual native evidence and limits

The root-operated first upstream-ESM run stopped immediately at the completed
guard. Retained terminal `/health` JSON is SHA-256
`1612b5e29c3507bb08e3528c445387741f638b27d4349b8c3cea07f9d2f51b3e`, with
12 attempts/arrivals,34 control attempts/ACKs, all34 accepted and no server
errors. Exact terminal `/receipts` JSON is
`/private/tmp/lykn-p09-s03-cdc.caBBlG/native-response-upstream-esm/stopped-receipts.json`,
SHA-256 `4c4723c4862fb46ba92db9a402dc1119139d65862467215abf3456c354f90e56`.
The root's preserved `iab-trace-part01.ndjson` is only a32-line prefix and does
not contain the completed failure record; it remains a literal partial capture,
not a reconstructed full trace. The exact completed-hook observation and stop
decision are root's direct IAB evidence. Raw receipt totals align with the
first11 completed cases' three ACK stages each plus only the completed case's
after-request ACK; no completed finally/restored ACK was accepted. No detached,
custom, returned-node or further mode case ran. Earlier protocol/backend and
GET-only guard evidence are separate and unchanged.

## Minimal prospective correction and disposition

The minimal source correction would compare these two saved plain-string
snapshots directly, without `(express …)`, preserving the existing sentinel
identity/text checks. The assigned B correction allowance is spent (5/5); CRC
made no edit and does not authorize another pass. The two exact source lines
remain under Operator hold. No further native action, retry, or S3-RF acceptance
is inferred. If the Operator authorizes any correction, the affected completed
and detached guard cases and the applicable fresh-mode browser sequence require
new exact provenance; preserve the11 prior positive actions and this stopped
failure as historical evidence rather than relabeling them as a clean full
matrix. All8 S3 acceptance rows remain OPEN.

## Addendum — full stopped primary and protocol grouping correction

Date: 2026-12-18. This addendum preserves the scope of the earlier partial
trace note above: at that time, `iab-trace-part01.ndjson` was the only copy
reviewed and it was a 32-line prefix. A later complete literal root capture is
now available at
`/private/tmp/lykn-p09-s03-cdc.caBBlG/native-response-upstream-esm/iab-trace-stopped.ndjson`,
SHA-256 `fb96bd58228cb9442ae4a3292c8ac69d49e97c1cab33d8a1e321d1a1a1db9975`
(127 records, 29,605 bytes). I read the complete retained file; it is root's
verified actual IAB print, not a replay or reconstructed continuation.

The complete trace shows the first 11 app controls each reached all three
accepted `after-request`, `finally`, and `restored` ACKs (33 total). On
`completed-action`, the actual `completed-trigger-event` is recorded first,
then `htmx-error-event` records the exact guard message
`completed-status guard changed context/DOM or lost its independent trigger`;
only the `completed` `after-request` ACK follows and is accepted. There is no
completed `finally` or `restored` ACK and no later detached/custom/returned
case. This directly confirms the observed failure ordering and retains the
static `.value` mismatch diagnosis above. The terminal raw receipt totals
remain 12 app attempts/arrivals, 34 control attempts/ACKs, all 34 accepted,
and no server errors. This is a stopped partial behavioral tranche, not a
clean full B matrix or S3 acceptance.

Protocol stdout at
`/private/tmp/lykn-p09-s03-cdc.caBBlG/response-b-protocol01/protocol.stdout`
was also read directly. It has three top-level `results` groups:
`per-run-case-stage-ack`, `application-guards-and-response`, and
`final-receipts`. The final-receipts group contains 12 ACK rows: 9 rejected
and 3 accepted. Correct any prior description of this output as “eight result
groups”; the three groups and 12/9/3 row totals are the observed structure.
These are the earlier protocol run's results and must remain distinct from the
later browser run's 34 accepted control ACKs.
