# Replaying the integrated checks

[Assignment](../cc-prompt.md) · [Scope](../../arc-plan.md) · [Typed examples](typed-examples.md)

Start with separate compiler and Book worktrees at the revisions in
the closing report. Use the repository toolchains. Use a temporary
directory outside the checkout for TMPDIR. Keep the default Cargo target
for the Make workflows. The release-profile binaries live under
target/release. Run the following from the compiler checkout with
BOOK set to the absolute Book worktree and DENO277 set to a directory
containing Deno 2.7.7.

```sh
export CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
make check
make check-cited-paths
PATH="$DENO277:$PATH" make bundle-size-check
target/release/lykn test --docs "$BOOK/src" --fence lisp
```

Run the Book steps in the companion checkout with COMPILER set to
the absolute path of that release executable. Keep the standalone
result separate. The project-root check above provides the testing
macros used by Chapter 29.

```sh
make test-build
make build-mdbook
unzip -t book/epub/Lykn.epub
"$COMPILER" test --docs src --fence lisp
```

Inspect the HTML and EPUB Chapter 10 pages 2-type and 8-option-result.
Keep the emitted heading, code and explanatory text together. The
lead logs store excerpts from both renderers. In a fresh directory
copy audit-test.lykn from the lead packet and run the following.

```sh
"$COMPILER" check "$BOOK/tools/book-audit/fences.lykn"
"$COMPILER" compile "$BOOK/tools/book-audit/fences.lykn" -o audit.js
"$COMPILER" compile audit-test.lykn -o audit-test.js
deno run --no-config audit-test.js
```

Expected output is `2 lisp,run 2 lisp 1 9 last`. The consumer checks
an indented opening, a multiline body, language filtering, blank block
elision and the last unterminated block. The original file failed to
check on release. The new field name is info because tag belongs to
the ADT. Keep the first witness failure as well as the passing consumer.

## Clean reader replay

From the compiler checkout, use an empty FRESH output directory and
an empty RUN directory. Copy the archived a22-s04-lead/reader sources,
project.json, deno.lock, frozen and prefix into RUN. Keep the archived
logs elsewhere for comparison. These are the accepted S02b controls.
Compile the Lykn observers again from source.

```sh
cargo build --release --locked --target-dir "$FRESH"
cp "$FRESH/release/lykn" "$RUN/candidate-lykn"
cp -R target/lykn/build "$RUN/build"
cd "$RUN"
mkdir main prefix-out
./candidate-lykn compile route.lykn -o route.js
./candidate-lykn compile observe.lykn -o observe.js
./candidate-lykn compile prefix-probe.lykn -o prefix-probe.js
deno run --no-config --allow-run=./candidate-lykn,deno --allow-read=frozen --allow-write=main observe.js main
deno run --no-config --allow-run=./candidate-lykn,deno --allow-read=prefix --allow-write=prefix-out prefix-probe.js prefix-out > prefix.log
LC_ALL=C sort prefix.log > actual.log
```

Require 140 main successes and compare all 85 lines in actual.log
to archived expected.log, the sorted accepted S02b result. The logs
include refusals and diagnostics. Reproducing the refusals is essential.
The scripts and captured results are included. Rebuild the binary,
the staged packages and the Book outputs locally.
