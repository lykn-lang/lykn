# S01 decision packet · 2026-12-23

Start with the [three design choices](contract.md) and the [review](../cdc-verification.md).
Read [the file experiment](local-result.lykn) alongside its [output](reader.txt).
The source includes instrumentation. Lines 103–115 are the central piece.
A concrete nested match stops each failed stage. Its depth and repeated
Err reconstruction motivate a language-level exit. The [helper controls](helpers.lykn)
are independent of the reader. The [prelude inventory](prelude.md) explains
why the example supplies its own family.

For the Book and guide walkthrough, see [Why and-then?](option-walkthrough.md).
This follow-up outline sits outside the frozen trial archive.

[Trial archive](trial.tar.gz) · [checksum](trial.sha256). It contains the
staged fs and named-options products, CC reader and fixtures, CDC controls
and raw observations, coordinator checks, earlier attempts and emitted
JavaScript. Standalone links above are byte copies. Only the archive has
the layout needed for relative imports. Scope is a local evidence packet.

## Replay captured observations and actual code

From this directory verify the hash, then unpack in an **empty** directory.
Keep the paths below relative to that root. Deno 2.9.6, Apple arm64,
compiler c69dbae38678bd0ebf096cb9f0315c5c1e65827d, Book 34fc767.
The first two validators check captured outcomes. The final three runs
execute the compiled local controls. Deny just the existing denied.json
fixture and leave missing.json absent.

```text
shasum -a 256 -c trial.sha256
tar -xzf /path/to/trial.tar.gz
deno run --cached-only --no-config --allow-read=target/local-result/lead target/local-result/lead/verify.js
deno run --cached-only --no-config --allow-read=target/local-result/cdc --allow-write=target/local-result/cdc/assertions.json target/local-result/cdc/assert.js
deno run --cached-only --no-config target/local-result/lead/helpers-native.js
deno run --cached-only --no-config --no-prompt --allow-read=target/local-result/cc/fixtures --deny-read=target/local-result/cc/fixtures/denied.json target/local-result/lead/reader.js
deno run --cached-only --no-config --no-prompt --allow-read=target/local-result/cc/fixtures --deny-read=target/local-result/cc/fixtures/denied.json target/local-result/lead/stripped.js
```

## Rebuild the evidence

Use a disposable source checkout at the compiler pin with its matching
bin/lykn, the cached dependencies, project.json and bin/lykn build.
Extract the archive there before running the following. Do not overwrite
the original packet. All paths following target/local-result/ stay private.
The author and independent reviewer describe their runs in cc/report.md
and cdc/report.md in the packet. Compile the individual Lykn drivers
below to adjacent JS with bin/lykn compile and an explicit output path.

```text
bin/lykn compile target/local-result/lead/prelude.lykn -o target/local-result/lead/prelude.js
deno run --config project.json --cached-only --allow-read --allow-write=target/local-result/lead --allow-run=deno,bin/lykn target/local-result/lead/prelude.js
bin/lykn compile target/local-result/cc/local-result.lykn -o target/local-result/lead/reader.js
bin/lykn compile --strip-assertions target/local-result/cc/local-result.lykn -o target/local-result/lead/stripped.js
```

Repeat the first command pair for lead/helper-probe, tail-probe, inject
and adapter-probe in that order. The inject driver derives adapters.lykn
from the exact reader source, substituting both host expressions only.
Compare lead/reader.out and stripped.out against the two fresh executions
above. CDC's sequence is replay, prelude-replay, lead-replay, reader-replay
and assert. Its driver sources record the per-route commands. Recompile
and execute in that order, using the coordinator's compiler-driver grants
with the write root changed to target/local-result/cdc. Generated symbol
suffixes, warning order and absolute locations may vary. Compare semantics,
paths within fixtures, case counts and control traces.

## Limitations and corrections

The first sandbox attempts at compiling the macro consumer returned OS
error 1. The same compiler worked with approved host access. Earlier CC
attempts and corrections are described in its report. Some are narrative
records only. lead/initial holds earlier generated outputs and the
typed-return driver failure. The generic prelude census initially returned
no hits using a nonportable word boundary. The corrected search is in
[the inventory](prelude.md). Helpers used in loops still attract unused
binding warnings, a witness for D-2609-UNUS. The injected source also
has deliberately unused inputs. Retain the compiler diagnostics and
negative results when comparing future implementations.
