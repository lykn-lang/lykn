# Native bundle-removal application fixtures

The compiler, bundler, runtime, controls and result are pinned in the
[verification receipt](../native-bundle-removal-gate.md). Copy each
workspace into a writable directory before building. Use one fresh copy
for each reproduction. The source and package configuration are complete.

| Workspace | Entry modules to bundle independently |
| --- | --- |
| `ownership` | `consumer`, `dead-public-alias`, `dead-public-shadow`, `dead-private-alias`, `dead-private-shadow` |
| `shared` | `consumer` |
| `runtime` | `tdz`, `getter`, `guard`, `consumer` |

Run the pinned `lykn build` and `lykn build --with-stable-intrinsics`
in each workspace. For each entry, choose the built `gate/<entry>.js`
from `target/lykn/build` or the reported generation's `packages` tree.
Run both emitted entries directly in Deno in separate processes. Bundle
each one with the pinned esbuild binary.

```sh
esbuild "$entry" --bundle --format=esm --platform=neutral \
  --tree-shaking=true --minify --metafile="$output/graph.json" \
  --outfile="$output/minified.mjs"
deno run "$output/minified.mjs"
```

Use a new output directory for every entry and mode. Make a second
readable bundle of each entry with the same options and without
`--minify`. Inspect the emitted expressions alongside the metafile's
`bytesInOutput`. Readable bundle comments may show source paths and
data-module inputs. The minified outputs and actual contributing bytes
establish which code survives. For the two private exclusive-support
entries, run the stable input again with `--ignore-annotations` and
compare its minified output byte-for-byte with the ordinary bundle.

The runtime TDZ and getter fixtures preserve the previously accepted
[forward-alias witness](../../../slice11-local-qualified-nominal-activation/artifacts/witnesses/d04-alias-tdz-proof.lykn)
and [named-guard witness](../../../slice11-local-qualified-nominal-activation/artifacts/witnesses/d06-named-guards/named-order.lykn).
