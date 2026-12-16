# Stream candidate static review

Disposition: blocked before server/browser handoff. Do not run the frozen
candidate as a completion probe until CDC issues a corrected candidate.

## Identity and independent check

- Candidate root: `/private/tmp/lykn-p09-v4-s02-streams.iteration04.20261216`
- Source workspace: `source-workspace`
- Manifest SHA-256: `2ffe99c50913da72977b7f9b0828a7394ff4c13924b1444f4305b6e9d3e36239`
- `shasum -a 256 -c ../streams-candidate-manifest.sha256` from the source
  workspace: all 54 rows `OK`, exit 0.
- Read-only inspection covered `server-streams.lykn`, `streams-observer.lykn`,
  the classic/ESM entrypoints, generated `server-streams.js`,
  `streams-observer.js` and `streams-esm-entry.js`, and the pinned upstream SSE
  source/output. No files were edited; no build, server or browser was run.

## Blocking finding: close event misclassified as unnamed data

`streams-observer.lykn` `persistent-message` special-cases only the
`named-check` event. Every other `htmx:sse:after:message` increments
`reconnect-count`, emits a `persistent-unnamed-swap` receipt and throws once
the count is greater than three. The emitted JavaScript preserves that path.
The source witnesses are `fixture/streams-observer.lykn:193-240` and its
generated output `target/lykn/build/htmx-fixture/streams-observer.js:147-185`.

The candidate's persistent attempt 5 sends `event: close-me`. The pinned
`upstream/dist/ext/hx-sse.js` dispatches `htmx:sse:after:message` for a named
event before it checks `hx-sse:close` and dispatches `htmx:sse:close`
(generated asset lines 289–303; exact asset is manifest-listed). The server
emission is `fixture/server-streams.lykn:220-227`, retained in generated
output at `target/lykn/build/htmx-fixture/server-streams.js:237-241`. Thus
`close-me` reaches the unnamed-message branch,
increments the count from three to four, and records `unexpected extra
unnamed event` before the close event resolves `close-promise`. The handler's
tracked failure is drained by `close-stream`, which then throws
`async-failures`; the final `streams-complete` receipt cannot be reached as a
successful completion. This blocks the required controlled close/removal
completion for HF-01 Sentinel C.

This blocks the controlled close/removal path for the HF-01 Sentinel C stream
specimen. It is separate from HF-02, whose native candidate03 remains accepted.

## Additional contract gaps in the frozen source

- `close-stream` removes `persistent-button` before it awaits the native
  `close-promise` (`fixture/streams-observer.lykn:243-255`; generated
  `target/lykn/build/htmx-fixture/streams-observer.js:187-199`). Since the
  pinned extension cleans up on element removal, an early click can make the
  observed close reason `removed` instead of the required server message. The
  UI does not gate this action on the `message` close already being observed.
  Root must not click until the actual server close receipt is present; the
  fixture itself does not guard premature removal.
- The finite request-finally handler only acts when state is
  `first-swapped` (`fixture/streams-observer.lykn:173-190`; generated output
  `streams-observer.js:133-145`). It does not count or retain all
  finite-source finally events, nor assert exactly one through EOF. The
  separate `terminal-close-count` is for `htmx:sse:close`, so it does not prove
  the required request-finally cardinality.
- The server records `Last-Event-ID` but not actual `Accept` for persistent
  requests (`fixture/server-streams.lykn:310-323`); finite request records
  method/path only (`fixture/server-streams.lykn:233-239`). Generic dispatch
  records method/path/Last-Event-ID and omits `Accept`
  (`fixture/server-streams.lykn:395-411`). The required actual Accept
  observation is absent from these server receipts.

The persistent stream records the actual UTF-8 byte array produced for each
frame in `enqueue-frame` (`fixture/server-streams.lykn:147-156`); the NUL
frame is authored at `fixture/server-streams.lykn:208-217` and compiled as a
string containing U+0000. This is source/emission evidence only. This
candidate has no `café` split-byte message or client decoder-boundary oracle,
so it does not establish that requested UTF-8 split-read case. The client uses
server gates and awaited receipts for ordering, but does not call htmx's
`waitUntil` API; there is no independent waitUntil-specific observation in
this candidate.

## Other reviewed gate properties and limits

The intended finite and persistent checkpoints are ACKed by browser code after
it observes actual DOM/state, rather than requiring the operator to release a
gate manually. Server gates have 12-second bounds; browser receipt/ACK calls
have 10-second bounds. The persistent close button can be activated after the
server's close event; no cursor checkpoint depends on an operator pause. The
button still permits premature removal as described above. These source-level
properties do not establish runtime behavior. The persistent page's exact
`hx-config` uses dotted HCON syntax, supported by the pinned parser; the
stale brace-JSON concern does not apply to this candidate.

There was no server/browser run, so no actual stream receipt, gate progression,
cursor header, close event, or cleanup outcome is accepted. The CC's build,
dist and Deno results remain attestation until independent replay. HF-03 final
full-workspace applicability and HF-04 remain open; no HF/HB row is closed by
this static review.
