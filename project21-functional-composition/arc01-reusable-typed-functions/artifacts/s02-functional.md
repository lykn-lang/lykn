# Top-level function signatures before the size refactor

[Arc](../arc-plan.md) · [S02](../slice02-stored-function-signatures/ledger.md) ·
[Early work](s02-early.md) · [Compiler freshness](embedded-compiler-freshness.md)
· [Replay archive](s02-functional.tar.gz)

Archive SHA-256 `08e7ecc1ddeefc2d2085c230cc8814ab294e649c2500d01de348388189658e11`.
Frozen input to S02a only. S02 remains open.

## Behavior

The exact function in the example works in isolation and beside generic
definitions. Capturing a literal 2 is sufficient evidence for the offset.
An arbitrary number might be infinite. Keep rejection of unproved
narrowing from a broad function even when one invocation happens to
print 42. The final array in the example is observable by evaluation.
Add visible output for readers before the teaching gate closes.

| Population | Result on checked, stripped, Public and browser |
| --- | --- |
| Existing 36 programs | All 144 outcomes match the S02 oracle. 40 compile rejections, 31 runtime failures, 73 completions. These include intentionally unsupported proposals. |
| Stored slots | 11 positive and 19 negative programs, 120 matching outcomes. |
| Lexical controls | 20 programs, 80 matches. The scalar set! case fails syntax and cannot prove mutation invalidation. |
| Local or ordinary results | 6 programs, 20 of 24 differ from desired. Ordinary return contradiction, bad local calls, missing finite proof, branch and positive local controls carry to S02b under ST-04. |
| Exploratory controls | 3 programs, 12 outcomes retained outside the acceptance count. |

Freshly staged Public tests passed 25/25. An earlier 23/24 run found
a branch diagnostic that omitted callback context. The corrected case
is included. Earlier lexical probes and failures remain in the archive.
The first full make check failed M6 on embedded delivery drift. After
mechanical sync make check passed 2,449 Rust tests in 70 groups with
zero ignored or filtered, 1,972 suite tests (121 steps) and 501 docs.
The first full passing check used the usual cache environment. M6 uses
its own cold cache. A second, isolated replay of all 380 observations
after packaging matched the earlier replay, including emitted source,
diagnostics and runtime results, normalizing only the absolute replay
root. The comparator caught one extra newline in one emitted program.
An earlier copied fixture had unadjusted absolute paths, producing extra
differences. The first isolated oracle run omitted expected-retries.txt.
Both conditions are retained with successful reruns.

## Browser compiler

DD-37 under pinned Deno 2.7.7 measured 847,332 bytes raw, 391,240
minified and 115,097 gzip. Up 470 from S01 and **409 over** the
114,688 byte limit. Exit 2. Track the [refactor](size-options.md)
separately. No release or parent acceptance follows.

## Replay

Export f388e149 into a new directory. Extract the archive there.
Apply packaged.patch with `patch -p1`, copy stored-functions.lykn
to examples/surface/, run `shasum -a 256 -c packaged.sha256` and
compare packages/lang recursively with crates/lykn-lang/embedded/packages/lang.
The earlier top-pre patch excludes the embedded copy. Use only one patch.
I verified the packaged reconstruction from the archive, the inventory
and the lexical expectations. Use a fresh absolute XDG_CACHE_HOME per
compiler and preserve the installed Deno cache. Run make check and the
pinned make bundle-size-check separately.

For a fresh run, copy functional/target/fp-inventory and
functional/target/p21-lead under target in the reconstructed source tree,
including the inputs and expected-retries.txt. Clear only generated
observations and outputs in the new copy before replay. Use these commands
in the reconstructed tree with fresh bin/lykn and target/release/lykn.

```sh
deno run --config project.json --cached-only --allow-read --allow-write=target/fp-inventory --allow-run=deno,bin/lykn target/fp-inventory/observe.js
deno run --no-config --cached-only --allow-read=target/fp-inventory --allow-write=target/fp-inventory/s02-matrix.txt target/p21-lead/check-s02.js
deno run --config project.json --cached-only --allow-read --allow-write=target/p21-lead/probes --allow-run=deno,bin/lykn target/p21-lead/observe.js
deno run --no-config --allow-read=target/p21-lead target/p21-lead/check-both.js target/p21-lead/probes/observations.json
deno run --config project.json --cached-only --allow-read --allow-write=target/p21-lead/probes,target/p21-lead/numbers,target/p21-lead/lifecycle --allow-run=deno,target/release/lykn target/p21-lead/native-observe.js lifecycle
deno run --no-config --allow-read=target/p21-lead check-scope.js target/p21-lead/lifecycle/observations.json
deno test --config project.json --cached-only --allow-read test/forms/{parametric-callables,higher-order-calls,contextual-callback-throw}.test.js
```

Use compare-refactor.js with two absolute fresh replay roots. The archived
JSON preserves original paths for evidence. The Lykn sources accompany
the generated tools. The native check field is repeated for all routes.
Public and browser verdicts use their own emission and execution.
