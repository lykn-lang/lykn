# Immutable cases · compiler handoff

## Change

Base `9640eba2`. The task compiler ends at
`438fdc2a94c3399004c62254dadeb9bacd160e02`. The paired Book is
`d805d824ca58cba83c2f4dfe1e07c94c028b0a32`. The final release binary
SHA-256 on macOS ARM64 is
`986b832aaefb075b5082f197b0f6fe5b64ca594176a71f6b2455d62297236bbd`.

- IC-01. `c82568ca` makes ordinary flat constructors freeze their
  return values and singletons. Nominal local owners finish the
  descriptor set, including the hidden owner, before freezing.
  Checked and stripped builds share the guarantee. Applied ADT
  arguments still erase. Foreign objects and nested referents keep their
  own mutability. Callable invalidation paths now stay local to their
  callable, including repeated parameter names in higher-order examples.
- IC-02. `e9299b62` covers writes to a known local singleton and
  freshly constructed case. [Correction 01](cc-prompt-iteration01.md)
  at `438fdc2a` follows actual write targets for delete, assignment,
  updates and cells. A swap on a cell held by the case writes that
  cell. A swap on the case would replace its own value slot. The
  tests distinguish both operations, lexical shadows and equality.
  Static diagnostics have deliberately limited reach. Runtime freezing
  still protects an aliased case when static evidence runs out.
- IC-03. An omitted producer profile now selects the frozen default
  for local owners. Emitted readonly declarations, v2 names and
  consumer verification agree. Existing explicit producer controls
  remain explicit. A supplied profile must be valid. A received
  value is never frozen or promoted based on its tag.
- IC-04. The embedded sources match. Pinned DD-37 measures 114,627
  gzip bytes against 114,688. The integrated tests and browser
  observations are in [S02](../slice02-rebuild-and-teaching/closing-report.md)
  and [independent verification](cdc-verification.md).

## Reproduction

See [compiler packet](artifacts/compiler.tar.gz) and the
[shared build logs](../slice02-rebuild-and-teaching/artifacts/rebuild.tar.gz).
Use the exact source pin in a clean worktree, run `make check` and
`make test-publishing` with Deno 2.9.6, then `make bundle-size-check`
with Deno 2.7.7 first on PATH. Only the pinned budget measurement
uses the older runtime. The scratch directories contain the initial
attempts as well as final runs. Native Cargo output, Deno cache and a
baseline source checkout are omitted. Recreate baseline source from
`9640eba2`.

## Attempts and limits

Initial serialized profile handling allowed a malformed mutable value.
Tightening it retained rejection. Clippy flagged duplicate branches.
The full native run found four suites still expecting writable output
or mixing an explicit v1 graph with a default producer. We inspected
actual products and kept deliberate v1 inputs explicit. A test edit
during a run invalidated binary freshness. The next clean run reached
the combined corpus and found a zero-field output check expecting an
unfrozen literal. That check now requires the freeze and tag. No
freshness bypass or bulk snapshot update was used.

Early browser measurements crossed the cap, including 114,717 bytes
after adding operator checks. Sharing binding traversal and removing
redundant copies recovered headroom. Only 61 bytes remain.
The pre-existing Public mixed bare and qualified binding issue is
[D-2612-MIXB](../../../backlog/discoveries.md). It remains independent
of the protection applied to a constructed value.
