# Erasure and real consumers

The [audit](audit.lykn) compared one and multiple local applications
under both profiles with and without generated assertions. Each of
the eight emitted modules had one Option namespace. The multiple
application source also declares Other, giving two factories in total.
The two differently typed Option:None values compare equal and the
Other singleton compares unequal. Replacing the number succeeds only
for the writable profile. The string stays `tea`. Checked and stripped
packages produced identical declarations. [Audit results](audit-observations.json)
and [recorded outputs](receipts.tar.gz) retain the counts.

The [producer](producer.lykn) exports monomorphic Reading and Legacy.
Only Reading uses the trial ABI. The [compiled Lykn consumer](runtime.lykn)
uses real ESM evaluation, a separate module URL and the generated JS
factories. It observes distinct owner and singleton identities across
evaluations, the expected brand and the shared factory and singleton
exports within one evaluation. The case slot resists replacement, its
referent changes, and ordinary and legacy writes work. Eight main
assertions and a stripped-package identity check [passed](runtime.log).
Generic exports remain outside L3. The declaration evidence concerns
the supported monomorphic package. It supplies no imported generic proof.

## Replay

Use a fresh candidate compiler checkout with release CLI built.
Copy this directory's Lykn sources, `deno.json` and three static
consumer fixtures into `target/iteration08/abi`. Run from the root.

```sh
home=target/iteration08/abi
cli="$PWD/target/release/lykn"
"$cli" compile "$home/driver.lykn" -o "$home/driver.mjs"
deno run --no-config --no-lock --allow-write="$home" --allow-run="$cli" "$home/driver.mjs" "$cli"
"$cli" compile --adt-producer-profile frozen-outer-v2 --adt-producer-owner Reading \
  --adt-producer-out-dir "$home/package" "$home/producer.lykn"
"$cli" compile --strip-assertions --adt-producer-profile frozen-outer-v2 --adt-producer-owner Reading \
  --adt-producer-out-dir "$home/package-stripped" "$home/producer.lykn"
"$cli" compile "$home/audit.lykn" -o "$home/audit.mjs"
deno run --no-config --no-lock --allow-read="$home" --allow-write="$home" --allow-run="$cli" "$home/audit.mjs" "$cli"
"$cli" compile "$home/runtime.lykn" -o "$home/runtime.mjs"
deno run --no-config --no-lock --allow-read="$home" "$home/runtime.mjs"
mkdir -p "$home/node_modules/@lykn-trial/frozen-outer" "$home/separate"
cp "$home/package"/{mod.js,mod.d.ts,package.json} "$home/node_modules/@lykn-trial/frozen-outer/"
cp "$home/package"/{mod.js,mod.d.ts} "$home/separate/"
deno check --no-lock --config "$home/deno.json" "$home/valid.ts"
deno check --no-lock --config "$home/deno.json" "$home/write.ts"
deno check --no-lock --config "$home/deno.json" "$home/owner.ts"
```

The driver must report 11 true and the audit nine true. Run
`generic-default-checked.mjs`, `generic-default-stripped.mjs`,
`generic-frozen-checked.mjs` and `generic-frozen-stripped.mjs` with
`deno run --no-config --no-lock` from the fixture directory. Expect
`true false` then `true 43 tea` or `false 42 tea`. The local package
layout is a manual copy of the compiler output for strict Deno resolution.
No registry installation or package publication was needed. The [valid
consumer](valid.ts) passes. The final two commands must fail with
[TS2540](write.ts) and [TS2322](owner.ts) respectively.

The first output-option and export trials used unsupported routes.
Direct JS paths needed explicit declaration hints for the type checker.
The first CC runtime check used handwritten JavaScript contrary to
the brief. Its log is excluded from the verdict. CC replaced it with
Lykn, and CDC independently compiled and ran the replacement. The
TypeScript files are static declaration inputs only.
