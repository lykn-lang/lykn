# Actual response caller handoff

The absent-caller input recorded by Arc07 Slice02 now has a concrete source
home: branch `codex/project09-arc02-core-request-swap`, dedicated worktree
`.worktrees/project09-arc02-core`, commit
`2be042c59ba734c06871f02f0596a1f307762fb7`, `lib/htmx/runtime.lykn`.
`request-get` constructs the real XHR/responseInfo, `handle-response` owns
beforeOnLoad/beforeSwap and outcome flags, and `swap-response` owns selected
innerHTML/settlement. The chosen compiler is exact
`7c61da5c94f96a2a4323e43602ffdaa422357e1f`, not Arc07's historical72c7 pin.

The owner uses ordinary boolean/control flow. A canceled beforeSwap returns
before assigning failed/successful; accepted mutable detail is reread before
the final shouldSwap branch. Public event objects remain ordinary shallow-
merged mutable objects with actual host references. This route supplies no
design benefit requiring a local/exported ADT, so no forced ADT was added.
This is a source-backed scoped design decision on an actual caller, not the
earlier absence of a product being mistaken for a product no-op.

The paired real upstream/candidate mutation and cancellation cases, default
settlement, native activation and real package/browser evidence live in this
slice's reproduction and independent-review records. Root observed actual
in-app execution; the independent reviewer ties those assets to source.

Keep Arc07 HC-03–05 and HA-03/04 composition pending. Slice01 explicitly has
only credentials/timeout in requestConfig. Slice02 now owns the full request
configuration/FormData/event construction surface and its source-derived
member checklist. Full staged typing, core+SSE composition, product-wide parity,
licensing/publication and release are not supplied by this caller handoff.
Arc07's accepted Arc01 oracle/older Slice01 compiler witness remains historical
evidence, not silently repinned whole-arc acceptance.
