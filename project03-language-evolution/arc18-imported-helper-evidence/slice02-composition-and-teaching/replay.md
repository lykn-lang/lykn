# Replay the M2 acceptance checks

Use compiler `6f2774dd` and Book `d305b49` in separate worktrees.
Run from the compiler root. Set BOOK to the absolute Book worktree.
Use the repository toolchain and Deno 2.9.6. Put the pinned Deno 2.7.7
first on PATH for the two browser build and budget commands only.

```sh
cargo fmt --all -- --check
make check
make test-publishing
bin/lykn dist
bin/lykn build --browser
make bundle-size-check
bin/lykn test --docs "$BOOK/src" --fence lisp
```

Follow the two independent examples in
`examples/surface/imported-receipts/README.md` in separate fresh directories.
For the second, compile the same counter again with `--strip-assertions`.
The ordinary and stripped counter both print `paid 0`. For the order
control, compile `lead/order.lykn` beside these producers in place of the
counter. Expect first, second and paid on successive lines. The mutable
and frozen-owner cases, two installations, malformed inputs and
declaration consumers also run under the source test suite.

From the Book root run `make test-build`, `mdbook build` and
`unzip -tq book/epub/Lykn.epub`. Compare the receipt definition and the
four files under Chapter 16's verified helper heading with the surface
example. Standalone compile failures intentionally omit the manifest.
The positive replay requires the actual graph. The Book sweep above uses
the compiler working directory for the Chapter 29 macro configuration.

## Packet verification

Extract [CC](../slice01-verified-helper-results/artifacts/implementation.tar.gz),
[CDC](../slice01-verified-helper-results/artifacts/independent.tar.gz) and
[composition](artifacts/composition.tar.gz) into the same empty directory
after checking [SHA-256](artifacts/sha256.txt) from the arc directory.
Keep recorded results separate from fresh runs. The composition packet
includes the original Lykn drivers, generated clients, logs, pinned
hashes and emitted products. The executable binaries and Cargo cache
are excluded. Original absolute paths identify the historical runs.

From the extraction directory run

```sh
deno run --no-config --cached-only --allow-read=review lead/audit.js
deno run --no-config --cached-only lead/lesson-final/counter.js
deno run --no-config --cached-only lead/lesson-final/stripped.js
deno run --no-config --cached-only lead/host-final/public/counter.js
deno run --no-config --cached-only lead/host-final/browser/counter.js
deno run --no-config --cached-only lead/classic-final/earth/classic/counter.js
deno check --no-config --cached-only lead/lesson-final/client.ts
deno check --no-config --cached-only lead/lesson-final/wrong.ts
```

The final command must fail with six type errors. The audit preserves
the exact denominators and the [disclosed differences](../slice01-verified-helper-results/cdc-verification.md).
It checks the captured results. Fresh execution of the full compiler
gates and fresh staging of the lesson provide separate evidence.
