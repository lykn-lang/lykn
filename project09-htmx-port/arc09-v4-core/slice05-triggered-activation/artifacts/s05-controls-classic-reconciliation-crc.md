# S05 controls-classic regression reconciliation

## Native and raw evidence

The retained browser primary
`/private/tmp/lykn-p09-s05-controls-run.CTzkwsnG/controls-classic-iab-primary.md`
has SHA-256 `c520a74f1b49e6a505674c02c2d2d59282d48980a2fb75e05e4d8bf9940c4820`.
The 15-line selected browser excerpt has SHA-256
`60e9fb9ee7a80ec6f6e9eeb9a31b413010d92098788919b8d7c3e00b3e1c4c5a`; the
actual held-before-abort state body has SHA-256
`e88dc648e607d89ab2f3cadcf9cbba8c0deb2aa8ff4f641e22f0525773556907`.
The primary reports one pass of each of the eight original actions, current
six API keys, actual cancellation, abort, unread-response rejection and
cleanup witnesses.

Final health SHA-256 is
`8ac3d270c3a7b8e21c6e6c03fd8852381ee958a51770666c91fc672aede321e8`; it
reports attempts3, arrivals3, controlAttempts4, controls2 and
acknowledgements4. Final receipts SHA-256 is
`77b6c26309b3be09c28fafb10280a44324fefcbf6eb59e896f3d0ba45b25ee61`.
Its three POST attempts equal the three arrivals in sequence: abort
`/controls/abort`, unread-response `/controls/reject`, and
`/controls/cleanup-stream`, all for run `controls` and current nonce
`s05-controls-c7-0001`, with expected body, partial request headers, source,
target and current URL. Four control attempts/ACKs are ordered:
`abort-retired` sequence0, `cleanup-first-seen` sequence1, `cleanup-done`
sequence2, and `cleanup-retire` sequence3.

## Cutoff and branch distinctions

The actual browser-held JSON is the before-Abort witness: it records
`held-before-headers`, response not created, request signal not aborted,
and no retirement ACK. The browser excerpt then records one native forwarded
Fetch `AbortError`, no client Response/raw capture, restored client resources,
and a before-ACK server-signal observation still false. The later raw server
view named `final-pre-header.json` is the same abort case **after retirement**:
it reports `responseCreated:true` and the native server-side
`requestSignalAborted:true`, with `abort-retired` ACK. These snapshots describe
different cutoffs. The server's final signal field is not a browser-derived
value and supports no TCP-disconnect or arrival-time inference.

The rejection branch's browser trace records the real extension Promise
rejection with the same unread raw HTTP200 response; the client finalizer
restores resources once and leaves the target unchanged. The server capture
contains the corresponding POST arrival; it does not encode the client's
body-read state.

Cleanup final state records one first fragment, stream cancellation, source
retirement, and a late write failure with the expected
`TypeError: The stream controller cannot close or enqueue`. The selected
browser trace independently records document-fallback finally, detached
original source with power removed and htmx state retained, one stale native
click with attempts3→3, stable surviving target node/text over501ms, and
cleanup ACKs2/3. The expected cancellation and late-write errors are retained
as this branch's outcomes, not recast as a clean EOF. No listener-array
length-zero or pairwise B handler equality claim is made.

The browser trace and server captures have separate provenance. The server
process exited130, port8157 is absent, and all33 post-stop manifest entries
matched. This is the bounded original controls regression only; it closes no
S05 acceptance row.
