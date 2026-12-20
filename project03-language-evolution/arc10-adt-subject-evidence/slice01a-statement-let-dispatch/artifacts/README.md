# How to repeat the dispatch checks

Use the [S01 baseline instructions](../../slice01-evidence-model-and-census/artifacts/baseline/README.md)
with the original language and Book revisions first. Retain that target
directory as OLD. Build the candidate CLI separately, with the same Rust
toolchain and lockfile. Use Deno 2.9.6 and a clean, built release workspace
for the Public import map. The drivers are Lykn sources. Keep their emitted
JavaScript in an empty scratch directory outside the repositories.

## Runtime and diagnostic controls

Set Q to this directory and H to the earlier [S01 artifacts](../../slice01-evidence-model-and-census/artifacts/).
Use absolute paths for the release CLI L, candidate CLI C, built release
workspace R, Deno executable D and scratch directory A.

```sh
cd "$A"
"$L" compile "$Q/tooling/dispatch.lykn" -o dispatch.js
"$L" compile "$Q/tooling/diagnostics.lykn" -o diagnostics.js
deno run --config "$R/project.json" --cached-only --allow-read="$H/controls,$Q/controls" --allow-write="$A/before" --allow-run="$L,$D" dispatch.js "$L" "$D" "$H/controls" "$Q/controls" "$A/before"
```

Expect a nonzero exit after writing all 42 rows. Compare the [release table](dispatch-before.tsv)
by value. Successful exits that print the wrong answer are failures too.
Continue in the same directory.

```sh
deno run --config "$R/project.json" --cached-only --allow-read="$H/controls,$Q/controls" --allow-write="$A/after" --allow-run="$C,$D" dispatch.js "$C" "$D" "$H/controls" "$Q/controls" "$A/after"
deno run --no-config --allow-run="$L,$C" --allow-write="$A/diag" diagnostics.js "$Q/diagnostics" "$A/diag" "$L" "$C"
```

The Public route uses the real compiler's default `lykn(source)` and runs
its output. A dash means no separate Public check. The diagnostic driver
uses the existing expression form as a control. It checks compile-time
acceptance and rejection text. A field type mismatch in these examples
is a runtime guard question. Successful compilation does not validate
the payload. The deliberately partial bound subject still compiles.

For the separate [23-case review](tooling/replay-repair.lykn), set T to a
fresh directory containing the built language checkout as `source`.
Use that checkout's project configuration for strict Public.

```sh
mkdir -p "$T/fixtures" "$T/target"
"$L" compile "$Q/tooling/replay-repair.lykn" -o "$T/replay.js"
deno run --config "$T/source/project.json" --cached-only --allow-read="$T" --allow-write="$T/fixtures,$T/target" --allow-run="$C,$D" "$T/replay.js" "$T" "$C" "$D" after
```

Repeat with the release executable in both positions and phase `before`
to reproduce the original failures. Each run records commands, exit
statuses, stdout and stderr in a phase-specific matrix under target.

## Migration comparison

Repeat the source check and sweep in the S01 instructions with the
candidate CLI and the original extraction report. Use the same source and
Book paths for the baseline and candidate so absolute input IDs agree.
Set NEW to the second target directory. Do not include the new Book
example in this frozen comparison.

```sh
"$L" compile "$Q/tooling/compare.lykn" -o compare.js
deno run --no-config --allow-read="$OLD,$NEW" --allow-write="$NEW" compare.js "$OLD" "$NEW"
```

The comparator rejects changed identities, hashes, annotations, exit
statuses, diagnostics, input text or successful example output. It accepts
a different order of otherwise identical diagnostic groups, including
their suggestions and multiplicities. Inspect `changes.json` on any
failure. Separately replay the [native observer](../../slice01-evidence-model-and-census/artifacts/census/README.md)
on a disposable candidate checkout. Compare both tables with S01.
The observer must never enter the tested production build.

## Paired Book

Run the CLI extractor again with the paired Book revision. Set REPORT
to its JSON result. Extract the added input and the stated exercise.

```sh
mkdir -p "$A/book"
"$L" compile "$Q/tooling/book-delta.lykn" -o book-delta.js
deno run --no-config --allow-read="$OLD,$REPORT" --allow-write="$A/book" book-delta.js "$OLD/population-doc-report.json" "$REPORT" "$A/book"
```

Compile each of `shipped.lykn` and `collected.lykn` with and without
`--strip-assertions`, then with the built Public compiler. Run the outputs
using the built workspace's project.json to resolve @lykn/consl. The
[Public driver](tooling/public.lykn) takes both file paths and writes
each result beside its input with the suffix `.public.js`. The two
lines must differ only in their delivery label. Check both in the rendered
HTML and the corresponding chapter of the EPUB.
