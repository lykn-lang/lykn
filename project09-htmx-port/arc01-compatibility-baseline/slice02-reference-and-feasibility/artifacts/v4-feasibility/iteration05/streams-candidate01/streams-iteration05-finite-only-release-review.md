# Streams iteration05 finite-only run — CRC isolation review

Disposition: **source guard supports CDC releasing a finite-only positive
native observation** on this exact C05 freeze. This does not accept the
persistent stream, the combined stream candidate, HF-01 Sentinel C, or any HF
or HB row. Root remains the sole server/browser operator.

## Frozen identity

- Exact source root: `/private/tmp/lykn-p09-v4-s02-streams.iteration05.20261216/source-workspace`
- Manifest SHA-256: `37c82cc9f4f2ee3cc9b33a25a59c86db400727c080fd5344f16fefd1e1deeef4`
- Command record SHA-256: `84c34162fb44b5250a4366d117d26585b467866cd8ad796e7e331cb868e52fa3`.
- Rechecked `shasum -a 256 -c ../streams-candidate-manifest.sha256` from the
  source root; all 56 entries are `OK`, exit 0. No candidate bytes changed.

## Startup isolation

The persistent button is authored with `hx-sse:connect` and explicit
`hx-trigger="click"` (`fixture/server-streams.lykn:80-82`, generated
`target/lykn/build/htmx-fixture/server-streams.js:92`). Pinned
`upstream/dist/ext/hx-sse.js:337-344` reads that trigger and registers a
trigger callback; it only calls `htmx.ajax('GET', connectUrl, ...)` from the
callback, not while processing the element. Both entrypoints call the shared
`initialize`, which loads/processes the document and receives `handlers-ready`
but does not synthesize a persistent-button click
(`fixture/streams-observer.lykn:357-439`, generated observer lines 262-299).
The persistent endpoint is only routed by `GET /streams/persistent`; the
finite page initialization does not request it. The Drain button is initially
disabled and its handler is click-only; `closeStream` is only invoked from
that handler. Therefore a root run that clicks **Run finite POST** once,
never clicks **Connect persistent GET**, and never clicks **Drain receipts and
finish** stays on the finite request path.

## Finite path applicability

The finite POST route has its own run-keyed first-swap, release-observed and
second-swap gates (`fixture/server-streams.lykn:232-307`, generated server
output lines 265-308). It writes the first unnamed frame, waits for its
acknowledged actual DOM/control observation, sends the exact named
`hx:release` frame, waits until the real source `finally` handler observes
settled control/indicator state, sends the second frame on the same stream,
waits for the second actual DOM observation, then records EOF and closes. The
observer verifies same-connection identity for both frames, counts every
finite-button `htmx:finally:request`, requires exactly one, and records one
separate finite terminal close receipt (`fixture/streams-observer.lykn:147-227,
373-414`; generated output lines 124-175, 272-287).

The finite observer has no listener for a native `hx:release` DOM event and
does not record the generic event's named payload in its finite callback. The
finite-only run can establish that the server wrote its named release frame,
the same response continued to a second observed swap before EOF, and the
actual source finally/settled state occurred in between. It cannot claim that
the named `hx:release` DOM dispatch itself was observed.

Finite receipt/ACK bodies are bounded on server and client; finite gates have
12-second timeouts and client waits/receipts have 10-second bounds. The server
records the finite request's actual `Accept`; the browser receipt includes
actual control and indicator values at first swap, finally settlement and
second swap. The server-only persistent `named-check`, cursor, NUL and close
events are not needed by this finite path. Neither blocked persistent
named-event observation nor persistent-close arming code is called if root
keeps to the three action limits above.

## Run limit

The finite-only observation can support the finite POST/release-effect/
second-swap/EOF/terminal-close sub-witness from actual receipts. It does not
exercise the `café` byte writes (those belong to the persistent route),
persistent GET, cursor transitions, native named `hx:release` event,
persistent close arming, or receipt-drain completion. Capture the actual
finite route/receipt cutoffs and stop before any persistent or Drain action.
No server/browser was run during this CRC check.
