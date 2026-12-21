# Function diagnostics before parametric syntax

**Promoted on 2026-12-21.** The [promotion receipt](artifacts/promotion-receipt.md)
records the compiler and Book fast-forwards, CI and verification of
both published editions. The earlier local acceptance record follows.

**Verified locally on 2026-12-20.** The compiler branch is
`codex/p03-l0-compiler-diagnostics` at `ee48ef22b25b24bd97e9b6913c0c2dd5e60e9d3e`
over `c2fdff16`. The paired Book is `codex/p03-l0-book-diagnostics` at
`c711761bd412c8b56eae98d3bad6c11a428c5488` over `262e1d3e`.
[Slice 04](../../project11-adt-research/arc03-parametric-type-contract/slice04-integration-and-staged-delivery/closing-report.md)
is accepted as design. This pair adds no parametric syntax.

## What readers can rely on

* [Return annotations](slice01-list-return-diagnostics/closing-report.md).
  A list in the return slot is a compile error even with assertion
  stripping. A supported named annotation still checks the returned
  value at runtime in a checked build.
* [Function declarations](slice02-function-head-diagnostics/closing-report.md).
  A list in the name slot gets a diagnostic at the offending syntax,
  before the native binder can project it as an atom. A class method or
  property named `func` remains valid.

The Luna contributors worked independently on both corrections. The
first composition missed nested declarations in native check. A first
repair passed the full suite yet [failed independent review](artifacts/independent/review-d80e2426.md).
The final version retains the selected classifier errors while visiting
executable expressions during strict analysis, including modules without
an ADT. The original anonymous-function validator remains intact.

## Verification

* [Migration and original controls](artifacts/migration.md). The reader
  census found five affected annotations in an already failing audit
  tool. No working caller needed a rewrite in this population.
* [Replay](artifacts/replay.md) and [candidate observations](artifacts/candidate.json).
  28 invalid inputs rejected and 16 controls preserved across native
  check, checked and stripped compile, and strict Public. All successful
  emissions executed, including the deliberately failing named guards.
  A separate quasiquote witness stays outside those 176 decisions.
* [Independent verification](cdc-verification.md) and [15 role controls](artifacts/independent/roles-final.json)
  cover the browser compiler too. Those invocations used the actual
  browser entrypoint under Deno. No browser UI run is claimed.
* Compiler `make check` passed on the frozen commit, including
  [2,291 Rust tests across 67 reports](artifacts/rust-gate.lykn),
  1,829 suite tests and 491 documentation tests. The previous attempt
  stopped on the stale-executable safeguard after a test changed during
  the build. The full restart rebuilt the executable and passed that
  same test. Its SHA-256 was
  `5566f43803430477692c39763f23331c1de5a59332ad7b6b67a76bfb42c2af1d`.
  The three focused Deno tests passed. Source, embedded and built
  classifier JavaScript matched. The browser bundle was 90,946 gzip
  bytes against the 92,160-byte limit. esbuild warned about the existing
  ordering of the `astring` browser condition.
* [Book and guides](artifacts/book.md). Ten passing fences, two
  intentionally invalid blocks tested separately, both renderings
  inspected, 15 build integration tests passed. The parametric
  Chapter 10 preview remains separate.

## Handoff

See the [ledger](ledger.md) and [retrospective](cdc-retrospective.md).
The [discovery register](../../backlog/discoveries.md) retains D-2612-QKEY
for keyword loss, D-2612-FATM for invalid emitted atom spellings,
D-2612-FSCN for stale audit tooling and D-2612-IMFN for native import
emission. No unrelated fixes are included. Macro-produced locations
can still be synthetic. The next dependent scope is
[L1 lexical types](../artifacts/parametric-delivery.md). Use the promoted
diagnostics as its starting point.
