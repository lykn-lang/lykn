# S01 · Required constructor lists on both compilers

[Plan](slice-plan.md) · [Ledger](ledger.md) · [CDC readback](artifacts/cdc-readback.md) · [Independent verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md) · [Evidence](artifacts/declaration-grammar.tar.gz)

Verified locally in `lang/.worktrees/p03-a22-constructors` on
`codex/p03-a22-constructors` at `494b1cbad69bc38d9e59bb391f91d19d8aadf80d`.
The parent is [green release ac262de0](../../arc21-lexical-composition/release-ac262de0.md).
No S01 promotion. The full fixture corpus, Book and human review still
belong to the [arc](../arc-plan.md).

## Surface and implementation

```lykn
(type Flag :constructors (Ready))
(type (Result T E)
  :constructors ((Ok :T value)
                 (Err :E error)))
```

A declaration takes one nonempty list after the keyword. The head,
typed fields, constructor values and match syntax keep their roles.
The old positional declaration fails. No compatibility mode or
`:implements` syntax was added.

- Native `classifier/forms.rs` unwraps the clause and preserves input
  nodes and diagnostic spans. `binding.rs` uses those occurrences
  directly, removing the second scan for bare constructors.
- Public `type-constructors.js` projects a clause for tolerant binding
  inspection and validates declarations. The classifier, expander and
  producer use that grammar. Generic owner facts carry ordered constructors.
  Lowering preserves the list. The emitter consumes classified entries.
  Checked import reconstruction now supplies the same clause shape.
  The embedded copy was refreshed. S02 still needs to prove fresh
  multi-file composition and macro-generated declarations.
- Export references, shadowed calls, property names and quoted syntax
  were checked in context. The quote check compares existing emission.
  It makes no claim that standalone `quote` is a runtime library.

## Verification

The 16-file commit tree is `efd43c046f6e881a9a2cc3d734eb7b67175bc3d0`.
Its binary diff matches the independently reviewed candidate at SHA-256
`e9d6d22293154fe3755f9561007130300dc9b7bb7bb50e6b216f804ba11e35b6`.
[Correction 01](cc-prompt-iteration01.md) changed only tests. The first
combined Rust result was 312 passed, one stale `:void` fixture failed.
Both optimized builds have SHA-256
`6cd397826863a8795ea2de44ad5936fb5c8c057ab14d106d65a7124b9bc2ccd0`.

| Final lead check | Result |
| --- | --- |
| Native classifier and binding tests | 313 passed, 1,209 filtered |
| Native CLI checked and stripped declaration test plus existing role and macro control | 2 passed, 299 filtered |
| Public and browser product tests with repository config and built packages | 6 passed |
| Optimized build, workspace Clippy with warnings denied, Rust formatting, committed cited paths | Passed, 66 documents and 601 historical entries |
| DD-37, Deno 2.7.7 | 117,236 gzip bytes, +308 from release, 5,644 below the cap |
| Five real programs × four routes | 20 identical emitted programs and matching runtime output |
| Five invalid declarations × four routes | 20 refusals before execution |

The control programs covered a sum with a payload, nested
`Response` / `Result` / `Option` with output 43, a constructor passed
directly to a callback with equal names on distinct owners, and copies
of `examples/surface/result-pipeline.lykn` and
`examples/surface/saved-composition.lykn`. Only the type clauses
changed between the inputs. The five bad inputs tested trailing
positional material, duplicate clauses, an extra `:implements` clause,
a keyword among names and an incomplete field. See the separate CDC
report for invalid head, arity, exhaustiveness, scope and role evidence.

The initial helper omitted a callback annotation. Its compiler error is
retained. Three unused-binding warnings on real loop references resemble
D-2609-UNUS. The emitted verifier uses all three and its deliberately
truncated input failed. An incorrect Cargo filter, a library invocation
selecting zero CLI tests and an OS-denied macro attempt are retained.
Only the corrected binary invocation with normal access counts.

## Replay

The packet SHA-256 is
`6bc50a7eca98821f993fa447fc432c90d7fa30774e3e2269b63df86ebe3de5d1`.
Extract in an empty directory. From its `target/a22-lead` run
`deno run --no-config --allow-read frozen-verify.js data/candidate/observations.json`.
Compare with `result.log`. This replay of the extracted evidence passed.
The packet excludes compiler binaries and build caches. For fresh observations
use isolated checkouts at the two pins, build the release CLI, stage
packages with `lykn build`, put the corresponding binary at
`./candidate-lykn` and copy `target/lykn/build` as `./build` beside the
observer in a disposable copy. Run the observer with `control` for the
parent and `candidate` for S01. Use empty output directories and the
respective input folders. Score the fresh pair with the same verifier.

```sh
deno run --config project.json --cached-only --allow-read --allow-write=data --allow-run=deno,./candidate-lykn observe.js candidate
```

At the task root the lead used these focused commands with
`CARGO_INCREMENTAL=0`, `CARGO_PROFILE_TEST_DEBUG=0`,
`CARGO_PROFILE_DEV_DEBUG=0` and `CARGO_TARGET_DIR=target/a22-cc`.

```sh
cargo build --release -p lykn-cli --bin lykn
target/a22-cc/release/lykn build
cargo test -p lykn-lang --lib -- 'classifier::' 'binding::tests::'
cargo test -p lykn-cli --bin lykn -- required_constructors_checked_and_stripped strict_parametric_nested_gate_respects_shadowing_quote_and_data_roles
deno test --config project.json --cached-only test/forms/required-constructors.test.js
cargo clippy --all-features --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
make check-cited-paths
make bundle-size-check
```

## Follow-up

The [discovery register](../../../backlog/discoveries.md) records
D-2612-MDUP for pre-existing duplicate names in ordinary Public emission
and D-2612-RLIT for reader shorthand. Review the latter with Duncan
in S04. S02 should start with fresh exported and imported owners,
generated type forms, qualified matches, module profiles and supported
macro output. Keep S03's corpus update and S04's integrated gates open.
The S01 branch still has positional fixtures. It is unsuitable for release.
