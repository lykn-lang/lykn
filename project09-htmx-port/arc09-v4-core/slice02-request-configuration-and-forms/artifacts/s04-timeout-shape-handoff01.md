# S2 static-review addendum: S04 request-timeout shape handoff

This is a separate disposition addendum to
`/private/tmp/lykn-p09-s02-denominator-disposition-01.md` (SHA-256
`21d3eb492ab1a3da0c961f22168ccee6b51a2cf50a53e3f6099f42a87c2b94ad`). It does
not amend the immutable composed source freeze or change S2 source. The
candidate source and emitted bytes cited here are exactly those in the freeze.

## Source comparison

Pinned upstream commit `b3ad39a947fe6ee48dd5e9958959e24964dac430`:

- `src/htmx.js:390–413` constructs the initial `ctx.request` literal with
  `validate`, action, anchor, method, headers, abort, credentials, signal, and
  mode. It does not preseed `timeout` or `requestTimeout` in that literal.
- `src/htmx.js:679–686` initializes timeout when the request is issuing. It
  reads `ctx.request.timeout` if present, otherwise `config.defaultTimeout`,
  and stores the returned timer handle in `ctx.requestTimeout`.
- `src/htmx.js:579` calls `__initTimeout(ctx)` during request handling;
  `src/htmx.js:627` clears `ctx.requestTimeout` during finalization.
- `src/htmx.d.ts:375–401` declares `timeout?: number | string | null` as an
  optional request option. S04 owns timeout parsing, timers, and abort behavior.

Frozen S2 candidate source SHA-256
`30f7b3b737f21c4a82194d5afa13b1e7944f05d89a8fd567676ccc8c3e091ae4`:

- `lib/htmx/v4-runtime.lykn:638–646` constructs request options with
  `:timeout config:defaultTimeout` at context creation.
- `lib/htmx/v4-runtime.lykn:563–568` resolves configured/per-request timeout
  and stores a local `timeout-id`; `:603–605` clears that local value in
  `finally`. The candidate does not currently expose upstream's
  `ctx.requestTimeout` field.
- The exact emitted runtime bytes are frozen at
  `/private/tmp/lykn-p09-s02-static-review-01/emitted/product/htmx/v4-runtime.js`,
  SHA-256 `0dbbde53c4abb332eeb1be8311a779a9d5c098db3e51b1e4e7afcf518cd3fe18`.

## Owner and evidence boundary

The difference is handed to S04 as an exact request-schema and timeout
lifecycle owner item. S2 does not close the full request schema, S04's timer or
abort behavior, or observable `ctx.requestTimeout` compatibility. S2's
`defaultTimeout` row remains assigned to S04. The S2 native fixtures do not
inspect this field, no timeout stimulus was run for this comparison, and no
dynamic parity claim is made. This is a pinned source comparison only; any
later S04 correction must use its own reviewed source candidate and applicable
native evidence.
