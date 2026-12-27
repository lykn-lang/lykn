# Optional return annotations · source review follow-up

On 2026-12-27 Duncan approved the following rule for return annotations only.

> Offer a missing return contract only when the definition proves the
> result satisfies that contract. Keep the author's parameters and
> explicit return annotations intact.

The [original NaN comparison](../../../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/named-reader.md)
motivates the requirement. The [definition boundary](local-type-evidence.md)
still applies. A later caller cannot supply evidence.

## Local implementation

The native CLI on `codex/p03-derive-returns` in
`lang/.worktrees/p03-derive-returns` at `e03a03b9` builds on release
`87359a59`. The shared implementation is in
`crates/lykn-cli/src/return_annotations.rs`. Guide 06, Guide 15 and the
Lykn skill document the feature. The Chapter 1 example is in
`src/part0/chapter1/3-running.md` on `codex/p21-a02-book` in
`.worktrees/p21-a02-book` at `10e5135`.

- `lykn compile --add-missing-returns` reports file, location, name and
  suggestion on stderr after successful normal compilation. Output and
  source stay unchanged.
- `lykn fmt --add-missing-returns` previews formatted source.
  `--write` saves it. `--check` takes precedence and never writes.
  Shorthand gains the required `:body` delimiter. No `:args` insertion.
- The first scope is ordinary top-level functions with single-expression
  clauses and simple parameters. Each clause has its own proof. A number,
  string or boolean can be proved from a literal, a checked parameter,
  a supported scalar operation or agreeing branches. Arithmetic must
  rule out NaN. Calls, ambiguous results, user macro files, kernel
  files and more complex signatures get no automatic annotation.
  Recheck and emit the proposed module before offering edits.
- General ADT return derivation and the named reader compiler finding
  remain separate. The command never asks the formatter to execute macros.

This is local implementation evidence. No source-review closure, hosted
CI, publication or release integration follows from this change.

## Local verification

See the [probe sources, captures and validation logs](return-assistance.tar.gz).
Archive SHA-256 `f4cac02a3738442236fcc334abe6926227b8cbcf2f31159e5de7515d7ab4ad77`.
Candidate binary SHA-256 `546af46468b125fa1e13d25f9f68ee6c43a88131ac79bb3b922b59f020fe0960`.

- The first six focused tests passed. On expanding to eight tests the
  run fixture lacked its project configuration. Adding an empty local
  project fixed the fixture. All eight passed, including a real checked
  execution before and after writing. Preview, check, repeat, invalid
  input, macro isolation and unchanged compilation streams are covered.
- The initial full run hit a sandbox I/O denial in the macro corpus.
  The next run stopped at two native test cases because the test
  source was newer than the debug CLI. A fresh CLI build cleared both.
  A sandbox retry encountered a separate host compiler preparation
  denial. With cache access all five native tests passed.
- Final `make check` with Cargo test and development debug symbols and
  incremental compilation disabled for disk space passed 2,511 Rust tests
  in 72 groups, 2,030 JS and Lykn tests with 121 steps and 504 documentation
  tests. The committed citation check passed on 66 documents. The Book
  build produced HTML and EPUB, the archive passed integrity checks,
  and the candidate binary from the release project root passed 560
  Book tests including the new example.
- Use the [existing observer protocol](../../../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/typed-boundaries.md)
  with group `comparison` and the candidate's built packages. All 12
  runs passed. The original and edited examples both printed
  `10 NaN 12 no true number`. The stripped outputs compared byte-for-byte
  equal. The edited Book example printed `0 3` on all four routes.
  Retain the observer's unused command binding warning.
- The retry example was absent on the release-based task. The replay
  used the actual example from `lang/.worktrees/p21-a02-composition`
  on `codex/p21-a02-composition` at `2ee2cd78`. Formatting with the flag
  preserved it byte-for-byte. Compilation retained unused binding warnings
  and execution passed.
