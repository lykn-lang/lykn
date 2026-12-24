# S02c · Cross-build verification

[Slice](../slice-plan.md) · [Original defect](../../artifacts/embedded-compiler-freshness.md)
· [Inputs, outputs and logs](lead-replay.tar.gz)

Archive SHA-256 `8b2dea7cb50a4e2d4ad09b523fbef7da92246efba66dc803bf33666e1a36a9c6`.
I extracted the archive and rechecked all nine source hashes and the
timing summary. The clean committed package also passed Cargo verification.

The candidate starts at c69dbae3 on codex/p21-compiler-freshness
in lang/.worktrees/p21-compiler-freshness. I used a second source
export and independent release builds. The callback changes are absent
from the freshness branch. No cache outside the temporary test roots was
cleared. All probes use Deno 2.9.6.

## Controls and outcomes

- The pre-repair A/B/A probe failed as intended. Both compilers used
  0.6.0-compiler-split. In the corrected probe both still report 0.6.0.
  Build A has the ordinary release compiler. Build B differs in just
  expander-core.js and its matching crate copy. Both have identical
  dependency metadata. B uses the [functional callback input](../../artifacts/s02-functional.md)
  only as a diagnostic witness.
- One initially empty directory for A/B/A and another for concurrent
  cold starts each retained both compiler identities. I compared all
  47 files under each identity recursively with the correct input.
  Running the fixture produced 42. The five emitted macro programs
  matched byte for byte. A further materialized compiler test rejected
  a stored function binding on A with the expected bind-arity message.
  The same input compiled under B and printed 42. This distinguishes the
  actual contents even when the macro prints the same result.
- After overwriting A's expander with B's and moving its reader aside,
  an A invocation restored both files. B and an unrelated sibling were
  unchanged. A separate /tmp root also worked through the macOS alias.
- Adding a source file broke make fresh-artifacts with the missing
  filename. Explicit refresh copied it. Moving it out caused the direct
  Cargo build to reject the extra embedded file. The next refresh
  restored parity. Replacing just expander-core.js broke incremental
  Cargo compilation, naming the file and the refresh command. The build
  left the stale copy untouched. Refresh and rebuild succeeded.
- The 130-file lykn-lang Cargo package verified offline. Its extracted
  compiler tree matched all 47 files. No publish or registry change.
- Ten alternating warm measurements per variant include process startup
  and macro compilation. Median 57.68 ms on the pre-change release and
  58.23 ms with A. Ranges 54.24–63.53 and 55.46–63.04 ms, respectively.
  Concurrent compilation was active. These samples do not establish a
  precise cost. A full warm hit reads the embedded files for comparison.
  A new cache directory is retained for each changed payload. No automatic
  removal is in scope.
- The first exported trial warned about an unused entry point and
  subsequent Clippy preflight caught collapsible guards. The corrected
  input separates the explicit refresh entry point. Earlier exports,
  receipts and failure logs are retained. Observer compilation also
  warned about used variables being unused. I inspected the generated
  calls and validated the observer against the old failing pair.

## Replay

Use two isolated copies of the source commit and a third at c69dbae3.
Check input.sha256 against the candidate. Use Cargo release builds of
lykn-cli, offline and locked. For B replace only packages/lang/expander-core.js
with variant-expander-core.js. Expect the incremental build to fail.
Run make refresh-embedded-compiler, compare packages/lang against
crates/lykn-lang/embedded/packages/lang and rebuild. Copy the CLIs
into a disposable standalone/ as A, B and base. To exercise added
and removed files in a scratch tree, copy deno.json within packages/lang
as freshness-probe.json, verify a failing make fresh-artifacts, refresh,
move the extra source outside the tree, verify a failing direct cargo
build, then refresh again. Verify standalone packaging separately with
`cargo package -p lykn-lang --offline --locked` on the clean source.

Run inside standalone/ with a populated DENO_DIR, no ambient project,
and the accompanying Lykn probes. Regenerate ab.js, compiler.js and
median.js with `./base compile` and the matching output argument.

```sh
deno run --no-config --allow-read="$PWD" --allow-write="$PWD" --allow-run="$PWD/base","$PWD/A","$PWD/B" ab.js > ab.log
deno run --no-config --allow-read=ab.log median.js ab.log
```

The first line of ab.log identifies both roots. The next three lines
give the sequence of IDs. Under each root use lykn/embedded/ID/packages/lang.
Compare it recursively with the corresponding packages/lang. With
DIR set to the absolute path to each extracted package, run

```sh
deno run --cached-only --no-lock --config "$DIR/deno.json" --allow-read --allow-write=slot.js compiler.js "$DIR" slot.js
```

A must fail at the binding. With B run `deno run --no-config slot.js`
and require 42. Repeat the macro compilation with XDG_CACHE_HOME set to
the shared test root after disturbing only the temporary A files described
above. Verify both full trees again.
