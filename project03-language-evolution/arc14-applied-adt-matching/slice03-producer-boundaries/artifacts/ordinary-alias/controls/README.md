# Ordinary wrapper replay

Use an isolated compiler checkout. Set `packet` to the absolute path of
the parent directory of this file's directory. Set `phase` to `before`
for `ade5f1bc` or `after` for the accepted repair. Use Deno 2.9.6,
an existing dependency cache and a separate XDG cache per build.

```sh
cargo build --release --locked -p lykn-cli
native="$PWD/target/release/lykn"
"$native" build
"$native" dist
config="$PWD/target/lykn/dist/project.json"
deno_exec="$(command -v deno)"
mkdir -p target/probe/target target/scope/target
cd target/probe
cp "$packet"/../native-wrapper/controls/late-alias-return.lykn .
cp "$packet"/../native-wrapper/independent/inputs/late-alias-child.lykn .
cp "$packet"/../witnesses/compile-public.lykn .
cp "$packet"/controls/{replay,verify}.lykn .
"$native" compile compile-public.lykn -o target/compile-public.js
"$native" compile replay.lykn -o replay.mjs
"$native" compile verify.lykn -o verify.mjs
deno run --no-config --cached-only --allow-read=. --allow-write=. \
  --allow-run="$deno_exec,$native" replay.mjs "$native" "$config"
deno run --no-config --allow-read=target/observations.json verify.mjs "$phase"
```

[Before](before.json.gz) and [after](after.json.gz) retain all streams.
The [verifier](verify.lykn) checks 16 distinct fixtures under both profiles
through native check, checked and stripped emission, strict Public and
browser. It distinguishes compile rejection from a thrown return assertion
and checks actual output even in stripped mode. The 28 Public/browser
observations with a bound seed call reject earlier on both versions.
Use [the standalone seed](direct.lykn) to reach the intended call.
Running the after verifier on the baseline yields [47 failures](negative.log).

For the [scope replay](../scope/replay.lykn), continue from the probe
directory. Run the final verification command only on the candidate.

```sh
cd ../scope
cp ../probe/{compile-public,direct}.lykn .
cp "$packet"/scope/{replay,verify}.lykn .
"$native" compile compile-public.lykn -o target/compile-public.js
"$native" compile replay.lykn -o replay.mjs
"$native" compile verify.lykn -o verify.mjs
deno run --no-config --cached-only --allow-read=. --allow-write=. \
  --allow-run="$deno_exec,$native" replay.mjs "$native" "$config"
deno run --no-config --allow-read=target/observations.json verify.mjs
```

The [scope verifier](../scope/verify.lykn) checks 70 distinct outcomes.
Fresh local aliases and sequential bindings print 23. The three stale
reads reject. A copied object prints 0 through the explicit fallback.
Native retains the existing inline-constructor restriction in `local`.
Compare [before](../scope/before.log) with [after](../scope/after.log).

Build `dist/lykn-browser.js` in the checkout root using
`bin/lykn build --browser` with Deno 2.7.7. Run `make bundle-size-check`
with the same pin. Return to `target/probe` with Deno 2.9.6 for execution.
The driver uses the classic bundle's global API in the same script.

```sh
cp "$packet"/bundle/driver.lykn .
"$native" compile driver.lykn -o driver.mjs
cat ../../dist/lykn-browser.js driver.mjs > "$phase-combined.js"
deno run --no-config --no-lock --allow-read=. --allow-write=. \
  --allow-run="$deno_exec" "$phase-combined.js" "$phase"
```

The [before](../bundle/before.json) and [after](../bundle/after.json)
records cover eight fixtures × two profiles in the shipped bundle
under Deno. They do not exercise a browser UI.

For the [additional checks](../bundle/extended.lykn), stay in
`target/probe` and use the candidate bundle. This driver also runs
the [nested example](../independent/inputs/nested-unproved-match.lykn)
without the mutation. It requires the fresh output 7, a grouped shadow
output of 23 and rejections at the typed call in the other four cases.

```sh
cp "$packet"/independent/inputs/{early-alias,direct-stale-outer,grouped-bind-stale,grouped-bind-fresh,nested-unproved-match}.lykn .
cp "$packet"/bundle/extended.lykn .
"$native" compile extended.lykn -o extended.mjs
cat ../../dist/lykn-browser.js extended.mjs > extended-combined.js
deno run --no-config --no-lock --allow-read=. --allow-write=. \
  --allow-run="$deno_exec" extended-combined.js after
```

Use a fresh output directory or preserve the first driver's `after.json`
before repeating. Both drivers store their output under that name.
