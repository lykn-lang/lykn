# Replaying the S03 transfer checkpoint

The independent reviewer used the two-file change saved as `10133c21`
on `codex/p03-a14-s03-producer-boundaries`. This records iteration 03.
Use an isolated compiler checkout with a fresh build and dist.
Set `evidence` to this directory's absolute path and `deno_exec` to
the absolute Deno executable. Keep Deno's cached dependencies available
when isolating the Lykn cache.

```sh
export DENO_DIR="$HOME/Library/Caches/deno"
export XDG_CACHE_HOME="$PWD/target/replay-cache"
cargo build -p lykn-cli
target/debug/lykn build
target/debug/lykn dist
mkdir -p target/cdc/baseline
cp "$evidence"/verify.lykn "$evidence"/dist-config.json target/cdc/
target/debug/lykn compile target/cdc/verify.lykn -o target/cdc/verify.mjs
"$deno_exec" run --cached-only --config target/cdc/dist-config.json \
  --allow-read=. --allow-write=target/cdc \
  --allow-run="$deno_exec,$PWD/target/debug/lykn" target/cdc/verify.mjs
```

The [driver](verify.lykn) generates 27 sources. It checks output and
exit status on positives and compilation failure on negatives. Review
the actual diagnostic in the [log](verification-final-corrected-oracles.log)
and [observations](observations.json.gz). A rejection alone cannot
identify which gate fired. For example, binding `if` as a variable
fails the reserved-word check.

The [initial expectations](pre-correction.log) missed four native
outcomes. The two redirected forms expand away the constructor and
produce `-1` in both native modes. Public and browser reject before
that expansion. The corrected run matched 108/108.

## Frozen profile

The exploratory frozen run used an unsupported native `-o` option.
Use stdout with that profile. With `Option` selected, native checked
and stripped output from [the example](positive-v2.lykn) each printed
`7`. The [staged compiler](profile-current.log) and the
[promoted compiler](profile-baseline.log) both reject the same source
on Public and browser. A single `js:typeof` triggers the existing macro
restriction. Construction alone and the boolean guard without
`js:typeof` both compile. The latter is an isolation control only.
It does not prove that a captured value is numeric.

The [F1 write analysis](../../../../arc15-frozen-outer-adt-producers/slice01-monomorphic-producer/artifacts/replay/independent/source-preflight.md)
rejects calls whose expansion could introduce writes outside its
inspection. In the compiler checkout at `10133c21`,
`packages/lang/surface.js` registers `js:typeof` as a built-in
one-argument macro, and `packages/lang/expander-core.js` rejects
macro calls in the selected module. A follow-up should distinguish
the compiler-owned operation using its resolved identity, retain
operand traversal and prove that user macros, shadowing, redirected
operators and writes in arguments cannot gain an exemption. Keep the
existing guard against user macro expansion. This is a proposal.

```sh
cp "$evidence"/positive-v2.lykn "$evidence"/profile-probe.lykn target/cdc/
cp "$evidence"/current-config.json "$evidence"/baseline-config.json target/cdc/
git archive 36da0b14 packages/lang packages/browser | tar -x -C target/cdc/baseline
target/debug/lykn compile target/cdc/profile-probe.lykn -o target/cdc/profile-probe.mjs
"$deno_exec" run --cached-only --config target/cdc/current-config.json \
  --allow-read=target/cdc --allow-write=target/cdc target/cdc/profile-probe.mjs current
"$deno_exec" run --cached-only --config target/cdc/baseline-config.json \
  --allow-read=target/cdc --allow-write=target/cdc target/cdc/profile-probe.mjs baseline
```

## Retained Slice 01 comparison

[CC's comparison](../restart-s01/replay.lykn) used the
[manifest](../../../slice01-local-qualified-arms/artifacts/witness-manifest.json.gz)
and [prior stage](../../../slice01-local-qualified-arms/artifacts/staged-observations.json.gz).
In a fresh worktree, decompress both under `target/replay-s01/`,
create `target/fixtures/`, and build the release CLI with
`cargo build --release --target-dir target/replay-s01/cargo`.
Use that CLI for build and dist, and to compile
[the Public driver](../witnesses/compile-public.lykn), the comparison
and [the summary](../restart-s01/summarize.lykn) into
`target/replay-s01/` under their respective names with extension `.mjs`.
Run the comparison and summary from the checkout root.

CC corrected a first use of `-o` with the profile, then restored the
native stdout in the recorded observations. All 380 archived rows
matched on compile status and runtime status, stdout and first error
line. The [summary](../restart-s01/diagnostic-summary.json) shows 28
changed compile diagnostics and 373 identical complete runtime
records. Seven stack traces include different output paths.
The [observations](../restart-s01/observations.json.gz) retain those
differences. This comparison does not reproduce the earlier 287
assertions as an independent count.

## Applied-return diagnostic

The [comparison program](iteration04-probe.lykn) runs eight examples
through the two Public entries. Compare [the baseline](iteration04-baseline.log),
[the rejected reorder](iteration04-candidate.log) and
[the narrower correction](iteration04-corrected-priority.log).
Only the two rows for the mutated parameter change from the baseline
to `db0b325e`. The checker still invalidates that parameter. It explains
the mutation when the applied result is unknown and the expression
contains no opaque call. An incompatible known result, including
`42` where an `Option` was required, keeps its own diagnostic.

The independent reviewer re-ran the reconstruction driver and frozen
controls at `db0b325e`. Both logs matched the recorded iteration 03
outputs byte for byte. The [final size check](browser-size-final.log)
uses the same 108 KiB temporary limit.
