# Streams iteration05 — CRC source/output review

Disposition: **blocked before a positive runtime acceptance run**. The
iteration05 source repairs several iteration04 gaps, but two required native
oracles still lack guards/observations. No server or browser was run.

## Identity and independent checks

- Exact dated root: `/private/tmp/lykn-p09-v4-s02-streams.iteration05.20261216`
- Source workspace: `/private/tmp/lykn-p09-v4-s02-streams.iteration05.20261216/source-workspace`
- Manifest SHA-256: `37c82cc9f4f2ee3cc9b33a25a59c86db400727c080fd5344f16fefd1e1deeef4`.
- Command/source record SHA-256: `84c34162fb44b5250a4366d117d26585b467866cd8ad796e7e331cb868e52fa3`.
- From the source workspace, `shasum -a 256 -c ../streams-candidate-manifest.sha256`
  verified all 56 rows, exit 0.
- Read-only inspection covered the stream/server Lykn sources, generated
  server/observer/browser entrypoints, pinned upstream assets and command
  record. No source/output was edited, built, served or run by CRC.

## Confirmed source/output improvements

The finite route writes the first unnamed frame and waits for the actual
first-swap ACK; writes `event: hx:release` with its blank terminator; waits for
the actual `htmx:finally:request` settlement ACK; writes the second unnamed
frame on the same response; waits for its observed swap; and only then records
EOF and closes. The observer checks source/held-control/indicator state,
retains and compares the same connection, counts finite-source final events,
and requires exactly one before completion. Server records actual `Accept`
for both finite and persistent requests and actual `Last-Event-ID` for
persistent requests.

Persistent reconnect attempts are ordered as normal ID plus named-check,
unnamed ID inheritance, id-only update, NUL-containing ID followed by an
unnamed frame, empty-ID reset, and named close-me. The server encodes the
`café` frame as four separate byte writes: prefix ending in `caf`, byte C3,
byte A9, and suffix. It records the actual byte arrays. The browser checks and
records rendered `café`; no source or command record claims that the browser
Fetch reader exposed C3 and A9 as distinct reads, so split-read decoder
coverage remains unproved. The command record explicitly retains this
boundary limitation.

The finish button begins disabled. The close route receipt is awaited,
`closeStream` waits for persistent and finite close promises, then removes the
persistent button, drains pending receipt promises and checks close reason,
abort signal, finite terminal-close count, exactly-one source-finally count
and second-swap state. Receipt POSTs and gate ACKs are acknowledged; observer
operations have 10-second bounds and server gates have 12-second bounds. The
server request-JSON helper is bounded. The persistent page uses valid dotted
HCON configuration with `sse.pauseOnBackground:false`. No source reliance on
an operator releasing cursor or frame gates within a short window was found.

## Blocking gap: native named-event dispatch is not observed

The observer only listens to generic `htmx:sse:after:message`
(`fixture/streams-observer.lykn:373-385`; generated output lines 272-274).
Its `persistent-message` branch inspects the SSE metadata field
`event.detail.message.event === "named-check"` and records that same metadata
(`streams-observer.lykn:230-257`; generated output lines 176-191). It does not
install a listener for the actual DOM `named-check` event and records no
actual custom-event target, `detail.data`, ID, or order. Thus a generic
after-message metadata record could pass without independently showing the
required native named event dispatch. The pinned extension source does call
`htmx.trigger(element, detail.message.event, {data, id})` before its generic
after-message notification, but the fixture does not observe that event as a
runtime fact. The required named-dispatch/no-swap witness is incomplete.

## Blocking gap: finish is armed before close predicates are checked

`persistent-close-observed` posts a receipt containing actual `reason` and
`aborted`, then unconditionally resolves the close promise, enables the button
and writes the literal text `finish-armed persistent-close=message`
(`fixture/streams-observer.lykn:285-298`; generated output lines 226-230).
It does not verify `reason == "message"`, `aborted == true`, or a
single-close count before enabling the control. `closeStream` checks reason
and abort only after the user clicks the now-enabled button (generated output
lines 232-247); the persistent connection has no close-event counter. The
literal readiness marker can therefore announce an expected result without
the actual event satisfying it. Completion must be armed only after the
receipt's native close reason/abort/count predicates pass.

## Other bounded evidence limits

The final clean `build`, `dist`, Lykn checks/lint and generated Deno checks are
CC-reported in the hashed command record, not independently reproduced by CRC.
Generated local Deno checks of the browser ESM entry fail on the expected
`file:///assets/htmx.esm.js`; the server maps `/assets/htmx.esm.js` to the
exact pinned asset, but a real HTTP/browser module-graph check remains due.
No runtime cursor header, named DOM event, finite release sequence, close
reason, rendered café or cleanup result is accepted here. The existing
split-byte writes do not prove distinct reader chunks. There is no
waitUntil-specific observation in this candidate. Final full-workspace HF-03,
HF-04 and HB composition remain open.
