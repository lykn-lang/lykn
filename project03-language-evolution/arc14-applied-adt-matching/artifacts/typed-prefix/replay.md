# Replaying the selected payload checks

Use a fresh compiler task checkout. The coordinator ran the repository
gate in a second detached worktree at the same commit. Keep separate
output directories for each attempt. The baseline is `5b895dcd` and
the Book main is `9c769baf`. Extract the [first packet](first-pass.tar.gz)
and the [final packet](candidate.tar.gz) separately. Both carry the
coordinator's Lykn sources. Use Deno 2.9.6 for the fixture runners with
the project dependencies cached. Use the project's pinned Deno 2.7.7
for the classic bundle and official DD-37 comparison.

## Product preparation

Run `make check` from the clean candidate root. In the replay checkout
run `make fresh-artifacts`, `bin/lykn dist`, then `bin/lykn build --browser`
and `make bundle-size-check` with the pinned Deno first on PATH for the
last two commands. Compare `packages/lang/expander-core.js` with
`crates/lykn-lang/embedded/packages/lang/expander-core.js`,
`target/lykn/build/lang/expander-core.js` and
`target/lykn/dist/lang/expander-core.js`. A fresh workspace alone
does not check the compiler files embedded in the CLI.

## Original failing grid

Set `root` to the absolute compiler root, `cli` to its `bin/lykn` and
`bundle` to its `dist/lykn-browser.js`. In a fresh scratch directory
copy the archived `driver/` Lykn inputs and `after/fixtures/` into
`driver/` and `after/fixtures/`. Run these commands.

```sh
cd after
mkdir -p out
"$cli" compile ../driver/replay.lykn -o ../driver/replay.mjs
"$cli" compile ../driver/classic.lykn -o ../driver/classic.mjs
"$cli" compile ../driver/verify.lykn -o ../driver/verify.mjs
"$cli" compile ../driver/compile-public.lykn -o compile-public.mjs
cat "$bundle" ../driver/classic.mjs > combined.mjs
deno run --no-config --allow-read=. --allow-write=out,classic-observations.json --allow-run="$(command -v deno)" combined.mjs
deno run --no-config --allow-read=. --allow-write=. --allow-run="$cli,$(command -v deno)" ../driver/replay.mjs build "$root"
deno run --no-config --allow-read=. --allow-write=. --allow-run="$cli,$(command -v deno)" ../driver/replay.mjs dist "$root"
deno run --no-config --allow-read=. ../driver/verify.mjs
```

The two 140-row runs each contain 14 sources × two producer profiles
× five routes. The 28 classic observations are shared. Require 168 unique
keys per stage, the specified diagnostics and actual output, and zero
misses. Compare the browser compiler API and the classic bundle including
the diagnostic text. The runner's console appends a newline on errors,
while the caught classic exception contains just its message.

On the original compiler, execute the commands individually through
the expected nonzero results. Each stage misses eight Public/browser
checks and four shared classic checks. The original baseline used the
same-revision task checkout's verified classic bundle because the
release checkout retained an older ignored file.

## Retained suites and Book

Use the [matrix protocol](../../slice03-producer-boundaries/artifacts/composition/matrix/README.md)
on fresh copies of the archived `matrix` and `nested` inputs and their
fixtures. Use the final `verify-matrix.lykn` in the former and
`verify.lykn` in the latter. The nested runner reads `cases.json`.
Only the original pre-repair experiment used the old descriptive
verifier. Save build and dist JSON separately and compare them.
Before the matrix dist run, copy `target/*-public.mjs` and
`target/*-browser.mjs` into `target/build-generated/`. Compile and run
`parity.lykn` after the dist run. Require 60 identical files.

Use the [teaching driver](../../slice03-producer-boundaries/artifacts/teaching-close/README.md)
on the pinned Book with the candidate CLI. Include §§5.2, 5.5, 10.3,
10.4, 10.6, 10.7, 10.8 and 14.4 in the `--fence lisp` documentation
run. Use the [consumer protocol](../../slice03-producer-boundaries/artifacts/composition/abi/README.md)
for actual JS behavior and the typed package controls.
