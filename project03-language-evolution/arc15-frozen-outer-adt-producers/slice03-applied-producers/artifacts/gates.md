# F1.3 gate receipt

Compiler `51bc61c1399a39a6bac515b865c99489242cccda` and Book `cbe9970732d2a6f570c2abfdf5af66794b8f5370`.
F1.2 comparison compiler `9ff3fcae3b6c2fdd9c71709a4d5db5c321b7e4cd`.
The earlier promoted writable baseline is `c11e41bf`.

## L2 matrix

Each of the workspace and staged replays covered 34 original sources across
both profiles and six routes. All **408 observations** passed per location,
including **184 executions** of emitted programs. The six additional sources
passed **72 observations** and **38 executions** per location. The primary
semantic diagnostic and default output comparison passed on both populations.
The ordinary JavaScript output, rejection evidence and runtime streams were
compared against the verified F1.2 compiler.

The deliberately reflective writer in the original ABI fixture still runs.
It reports the formerly writable slot as non-writable and non-configurable
for v2, and the reflected write leaves the original value in place.
A separate direct alias write receives the frozen-owner diagnostic. A
regular recursive List keeps its original tail references and one shared
empty case. Typed Option and Result instances use existing L2 construction
checks. Freezing an outer Option leaves a referenced case of the other owner
writable.

The broader archived L2 C3 program passed 71 inputs through five routes in
the ordinary profile. Workspace and staged reports were byte-identical.
This includes the current Chapter 10.8 examples. The real Node and Deno
ESM and strict TypeScript package replay from F1.2 also passed against the
final compiler, including declarations, mixed owners, loader identity and
private package isolation. A generic package request failed before creating
an output directory.

## Distribution, runtime and compiler gates

`make fresh-artifacts`, `bin/lykn dist`, and
`bin/lykn build --browser` produced the actual compiler and packages.
The release binary SHA-256 is
`0a82e5dce7ad762fa66296784a27c3e6444b7ed7fbbc86029cfc05182bdcfe32`.
The staged project manifest SHA-256 is
`395a34cd02282b0d3dce87a2cea5e61ccee95af0933a44421c83a28d9b6d0dea`.

The classic bundle passed 80 actual program and diagnostic
comparisons across both profiles. The in-app browser compiled and
imported both variants of the exact Book example. Its ordinary console
output was `true`, `true`, `false 17`. Its frozen console
output was `true`, `false`, `true 23`. The classic JS used
in-app is byte-identical to the final build, SHA-256
`e92cf460346f819bdb7dffd5e0a9b8cb4b13db5dcd361babb2d8b22a527f0a9d`.

The CI Deno 2.7.7 `make bundle-size-check` measured **97,959 gzip
bytes**, 3 more than F1.2 and 345 under the 98,304 budget.
`make check` passed with 2,340 Rust tests and doctests, 1,859 JavaScript and Lykn tests with 121 steps, and 495 language documentation tests.

## Paired Book

Chapter §10.8 covers one `None` shared by multiple typed bindings and
an `Option` that can hold a still-mutable `Reading`. The original
and both native v2 assertion modes ran the extracted source through
`lykn compile` and `lykn run`. The source-level writer was rejected
with and without assertions. Thirteen scoped §10.8 fences and six prior
§§14.4 and 16.6 fences passed. The HTML lesson, outputs and cross-reference
were visible in-app. The EPUB included the same lesson and passed archive
integrity verification. The 15 Book tool checks also passed.

See the [independent verification](../cdc-verification.md),
[replay instructions](replay/README.md), and
[L3 handoff](l3-handoff.md).
