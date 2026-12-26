# Stable callback forwarding

[Slice](slice-plan.md) · [Ledger](ledger.md) · [Independent review](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

The lead verified the frozen change at `ac262de08cb94b4ef7b2e6f73af3fcf9d012e21a`
on `codex/p21-a02-composition` from release `692c6bdd`. No release or
remote branch changed. The [lexical trial](../../../project21-functional-composition/arc02-generalised-composition/artifacts/lexical-imports.md)
is distinct from this prerequisite. No public declaration or package
is delivered by the compiler change.

## Why the repair is narrow

When the checker analysed `(relay (start x) finish)`, evaluating the
first argument erased the proof for `finish`. The call can affect
ordinary values. It cannot, by itself, replace a distinct parameter in
the generic function being checked. Public and browser now retain only
current callable parameters with the same name **and identical fact**
after a call to such a parameter. A nearer binding with the same spelling
does not qualify. The direct change has one JS source, one refreshed
embedded mirror and five regression tests. Native already passed both
positive controls. No operator-specific exception, argument swap,
signature widening, public API or source idiom changed. The previously
taught forms remain valid. No Book, guide or skill update needed for
this isolated parity repair.

## Lead verification

The patch SHA-256 is
`867a86ebf330e8077fa31db27a94c4551399f5274262d898ff8c64ef35118fec`.
After the focused checks I ran `make refresh-embedded-compiler`,
`CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 make check` and the
pinned Deno 2.7.7 `make bundle-size-check`. The Cargo settings reduce
local disk use. The normal test selection remained in place. The committed
diff matched the tested patch byte for byte, and the committed
`make check-cited-paths` passed for 66 documents and 601 historical citations.

- The 70 Rust suites passed 2,478 tests with zero ignored or filtered.
  The language suite passed 2,000 tests with 121 steps. Documentation
  passed 502. Browser size reached 116,928 gzip bytes, up 62 from S05
  and 5,952 below the 120 KiB maximum.
- The release and candidate CLI hashes begin `66cb5cf1` and `dee54ec7`.
  Source, embedded and built JS match `45038d8a`. The focused precursor
  replay used the release CLI with the candidate expander. The final
  replay used the rebuilt candidate CLI and expander on all 2,112
  historical observations. The raw comparison exited 1 on six final
  warning-order changes. The existing narrow D-2612-UORD comparison
  exited 0. Neither result replaces the other. The local lexical trial
  retained all 44 outcomes. The Option author example also matched.
- CC preserved the initial implementation and fixture failures.
  The [correction](cc-prompt-iteration01.md) discarded the wide name
  scan. An extra closing delimiter caused two interrupted draft runs.
  A separate supervised release probe confirmed D-2612-RPAR on a lone
  closing parenthesis. Native reported the location. The public reader
  exceeded 1,800 ms. Keep it separate from the forwarding disposition.
- The first CDC scorer expected a module containing an unrelated
  `js:eval` call to be accepted. Two JS routes instead reached the
  restriction on macros in a generic module. I removed the forwarding
  pattern entirely, leaving a generic identity plus the unrelated call.
  Both 692c6bdd and ac262de0 produce 6 and 4 on native, checked and
  stripped. Both Public and browser refuse both versions with the same
  macro diagnostic. See `data/isolated` and `built/data/isolated`.
  Keep the failed expectation and that language difference visible.

## Independent disposition

CDC verified 11 primary cases over four routes per version. Baseline
had 16 executions and 28 refusals. The repaired candidate had 28
executions and 16 expected refusals. The two separate macro cases
per version retained the native/JS difference. Five new product tests
passed independently with 32 filtered. The lead verified all three
scores after extraction, including the original failed expectation.
The packet has SHA-256
`51c3dc4be3ddea7fbb01d21390ea751854ce67308bb98da484321cfef4cc2378`.

## Replay

The [packet](artifacts/forwarding.tar.gz) uses paths relative to the
task's ignored target directory. It includes the CC and CDC materials,
lead patch, tests, observed failures and fresh output. It omits caches,
builds and CLI binaries. Recreate historical comparison with the
[release packet](../../../project21-functional-composition/arc01-reusable-typed-functions/artifacts/release-692c6bdd.tar.gz)
extracted alongside the slice packet. Set `prior` to the absolute path of
the extracted `p21-release-692c6bdd/export`. From `p21-lead/s02/final` run

```sh
old=/Users/oubiwann/lab/lykn/lang/.worktrees/0.6.x/target/p21-release-692c6bdd/export
new=/Users/oubiwann/lab/lykn/lang/.worktrees/p21-a02-composition/target/p21-lead/s02/final/export
deno run --no-config --allow-read compare-warnings.js "$prior" export "$old" "$new" >actual
cmp actual reviewed.log
```

For a fresh run use the same release inputs and `replay.js` from
the candidate export with the CLI at both `bin/lykn` and
`target/release/lykn`. Stage the packages with `bin/lykn build`.
The extraction preserves the observer scripts under `export/target`.
Run `deno run --no-config --allow-read --allow-write=target --allow-run=deno ../replay.js "$prior"`
from the fresh export. Supply its absolute path as the new root.
