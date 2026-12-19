# Shared shadow capture fixture

Copy `shared` to a writable directory. From its root, build once with
the ordinary Lykn CLI and once with `lykn build --with-stable-intrinsics`.
Use `gate/consumer.js` in the ordinary build tree or in the stable
generation's `packages` tree. Run each emitted entry with Deno 2.9.6.
Use both outputs as independent inputs to real esbuild 0.27.4, with
`--bundle --format=esm --platform=neutral --tree-shaking=true`.
Keep readable and minified ESM and metafiles in separate output paths,
then execute the minified bundles with Deno.

Find the live `Array.isArray` capture and both of its use sites, rebuilding
with the public case checkpoint as a baseline. The numeric `Number.isNaN`
read from the dead owner should survive in that baseline and disappear
with the host-capture fix. The emitted data import in the current
unbundled generation should include both named slots as input. Compare
the runtime stdout from native and minified routes within both runs.
The [checkpoint receipt](../native-host-capture-removal.md) records
the expected output disposition and pins.
