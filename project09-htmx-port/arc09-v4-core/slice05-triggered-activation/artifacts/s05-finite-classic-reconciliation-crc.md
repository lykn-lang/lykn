# S05 finite classic regression reconciliation

## Applicable frozen inputs

The actual frozen root `/private/tmp/lykn-p09-s05-finite-classic.NGWMrrFF`
passed all32 manifest entries. Its fixture, target, upstream and `main.js`
match the accepted S04 finite classic root; its candidate19 files and
`classic.js` match the reviewed c7 stage02 package. The classic bundle is
`1fe717fb31a862946855f5f55af7e3f338d87b5cb311f3f5947467f4078f7296` and
`main.js` is `36a7814630242c6122ce443e5bf019a39b14ccfa09f6043c94d2701bfdea9ee9`.
The live GET guard and process retirement are separately attributed to the
root/CDC record; this review uses the retained raw artifacts only.

## Browser trace and server records

The retained browser primary
`/private/tmp/lykn-p09-s05-finite-run.3Yr2N40C/finite-classic-iab-primary.md`
has SHA-256
`e95afdbf5c77dc3417411498a99ed09b109f5f2fb7fe2cd3d12646b033b286a4`; its
24-line DOM trace has SHA-256
`553403443f3160a8de95a96211503089c7eef48800ebd5de6c8b58ecd035d33f`.
The trace independently records candidate-classic htmx 4.0.2, original
vendor load and config mutation after process, followed by one click. Both
init and registry observations list the six API keys exactly:
`HCON`, `attributeValue`, `htmxProp`, `triggerHtmxEvent`,
`parseTriggerSpecs`, `onTrigger`.

The first held observation occurs at 772.2000007629395 ms against configured
500ms; signal is not aborted, control remains disabled, indicator active and
finally count is zero. The trace records one original-form `hx:release` with
empty data and ID, the header event, one finally with same context/raw
response, restored control/indicator before release ACK, then second and
empty-frame content, four ordered ACKs and one `ended` close. The recorded
`requestTimeout` value is numeric `3` before response and in finally. The
recorded handle value and `hasTimeout` field do not prove an active timer after
finalization. No ordinary after-request rows or browser warning/error entries
appear in the trace.

The actual retained final health body SHA-256 is
`a704de0c4dab2b5e9683aaceb968b0551cf96196a54e33c07c0e6853b5f70c21`; it
reports one stream and one ingress at the post-action capture. The final
receipt body SHA-256 is
`fe1b38cff6a6511d656a94423ecbbb28e57f7abf2036561f80c4f79d4a793df0`.
Its sole ingress and arrival agree: one POST `/stream?runId=native`,
`probe=finite-post`, current URL with the pinned nonce, source
`form#stream-form`, target `div#stream-target`, partial request type, and
`Accept: text/html, text/event-stream`. Four accepted receipts are ordered
first/release/second/empty at sequences0–3. The stream is closed, not
cancelled, timed out or failed; errors are empty. These server-side records
are distinct from the browser trace and support its stage ordering without
being presented as DOM observations.

## Scope

This reconciles one actual finite classic compatibility action using the
unchanged original SSE consumer. The owned browser process exited130 and the
retained post-stop manifest comparison reports no root changes. No action or
server protocol was replayed here. The evidence does not establish persistent
SSE support or close any S05 acceptance row.
