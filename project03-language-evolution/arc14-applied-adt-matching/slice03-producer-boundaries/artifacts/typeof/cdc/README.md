# Independent S03 iteration05 verification

Reviewed base `db0b325e6cdd821fddaead29c1c994a43cb817e8` plus exact CC diff SHA256
`012e0f62c30009a4d9a024480ae25fc18bdc462194ef63b01bcbe98e84ae0724`.
Only the three reviewed product files were copied into this detached worktree.
No implementation was authored by the reviewer.

Checker SHA256 (source, tracked embedded, fresh build, fresh dist, fresh native
materialization): `0216615283f75bc6e9efced495a6ce9e5b20350208626d8b6f2dd79651f216b4`.
Product test SHA256: `212130d195d1de5e3acc9f39f66be9e8c558410befbf729408379bce449df915`.

## Results

- Fresh cargo native build, CLI build and dist succeeded.
- Focused frozen producer/construction/callable suites: 37 passed, zero failed.
- Native library suite: 1414 passed, zero failed, with an owned XDG cache.
- Book runner: all 48 checks require compilation and execution success and exact
  stdout; all 48 pass. No profile rejection exemption remains in the driver.
- Independent `verify-typeof.lykn` captures 84 observations in each of two
  environments: clean archived db0b325e source and the candidate dist. These
  observations preserve diagnostics and actual runtime results, including four
  inherited v1 runtime failures from qualified local-alias examples. They are
  not reported as successful ordinary alias semantics. Under v2 those aliases
  fail the selected-profile macro restriction. Baseline replacement registration
  and generated typeof-head macros admit strings as Option<number>; candidate
  rejects both. Genuine monomorphic typeof and guarded reconstruction succeed
  under both profiles; generic standalone typeof keeps the independent L2 gate.
- Native materialization control compiles a real user macro, runs printing 7,
  and materializes the exact checker hash above in an initially absent cache.

The baseline Book matrix records 40 execution successes and eight failures from
frozen Public/browser applied reconstruction. The final matrix removes all eight.
The initial controls runner needed an explicit return in its registration-replacement
callback because the initial emitted arrow/object form was invalid JavaScript.
The corrected helper, not that failed load, supplies the behavior observations.

## Portable replay

Use a checkout containing the reviewed candidate. Put this evidence directory
at `target/cdc/`. Retain source `.lykn`, JSON configs, logs and observations;
generated `.mjs`, cache directories and `baseline-stage/` can be regenerated.
Set `DENO_DIR` to the existing dependency cache before isolating `XDG_CACHE_HOME`.
Set `deno_exec` to the actual absolute Deno executable and `native_exec` to the
actual absolute `target/debug/lykn` below. The recorded host used Deno 2.9.6.

From the compiler checkout root:

```sh
cargo build -p lykn-cli
target/debug/lykn build
target/debug/lykn dist
deno test --config project.json -A test/forms/frozen-outer-producer.test.js test/forms/parametric-type-construction.test.js test/forms/parametric-type-callable.test.js
XDG_CACHE_HOME="$PWD/target/cdc/replay-library-cache" cargo test -p lykn-lang --lib
target/debug/lykn compile target/cdc/verify-typeof.lykn -o target/cdc/verify-typeof.mjs
"$deno_exec" run --cached-only --config target/cdc/control-config.json --allow-read=. --allow-write=target/cdc --allow-run="$deno_exec" target/cdc/verify-typeof.mjs final
mkdir -p target/cdc/baseline-stage
git archive db0b325e packages/lang packages/browser | tar -x -C target/cdc/baseline-stage
"$deno_exec" run --cached-only --config target/cdc/baseline-config.json --allow-read=. --allow-write=target/cdc --allow-run="$deno_exec" target/cdc/verify-typeof.mjs baseline-full
```

`control-config.json` imports fresh dist; `baseline-config.json` imports only the
clean archived source. The driver resets the real macro registry between cases,
uses the real exported registry for replacement controls and executes emitted
code. Each observation includes the actual compile and runtime outcome.

For the Book matrix, enter `target/cdc/book/` (the included empty project.json
is required by `lykn run` in this otherwise isolated directory):

```sh
"$native_exec" compile verify-book.lykn -o verify-book.mjs
XDG_CACHE_HOME="$PWD/replay-cache" "$deno_exec" run --cached-only --config compiler-config.json --allow-read --allow-write=. --allow-run="$native_exec" verify-book.mjs "$native_exec"
```

This compiles and executes each native checked/stripped/Public/browser output
for both producer profiles. The native frozen route uses stdout rather than the
unsupported `-o` option. The six inputs are the three exact Book fences plus
applied seven/string/NaN variants, produced by the Lykn driver.

## Archived evidence

- On the compiler task branch, `git diff db0b325e 725bccc4 | shasum -a 256`
  reproduces the reviewed diff digest.
- [Focused tests](candidate-focused.log.gz) and [native library tests](candidate-native-library.log.gz)
  retain the test outputs.
- [Independent controls](verify-typeof.lykn) produced the [baseline](baseline-full-observations.json)
  and [candidate](final-observations.json) records. Inspect the diagnostics and
  runtime fields. A successful driver exit only means the observations completed.
- [Book runner](book/verify-book.lykn) and its three source extracts accompany
  the [baseline](book/book-baseline-observations.json) and
  [candidate](book/book-candidate-final-observations.json). Preserve the
  candidate's generated `observations.json` separately on each run.
- [Native macro](materialize.lykn) and [output](materialize-runtime.log)
  retain the fresh materialization witness. Compile with an empty
  `XDG_CACHE_HOME` and compare the cached expander to the checker digest above.

No make check, pinned browser-size, whole Book gate, promotion or publication
was performed by this reviewer. The coordinator owns those gates. This review
accepts only the bounded iteration05 change, not slice closure.
