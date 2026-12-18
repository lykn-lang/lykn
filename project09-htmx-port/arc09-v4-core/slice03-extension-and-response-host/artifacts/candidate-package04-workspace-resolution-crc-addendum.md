# Candidate package04 workspace descriptor resolution: CRC addendum

Date: 2026-12-18. This supersedes the cold-consumer limitation in the prior CRC review for the newly supplied cold-workspace packet only; the earlier import-map run and its historical limitation remain preserved.

## Exact inputs reviewed

- Workspace root config `/private/tmp/lykn-p09-s03-cc/candidate-package04/cold-workspace/deno.json`, SHA-256 `4834c6e197ae1f04d8beb223c69a6ada498c05bf7d3d837b5c2e3e5a0a28b88c`, declares the actual staged package directory and consumer as Deno workspace members.
- `cold-workspace/packages/htmx/deno.json` SHA-256 `a0413699d832483f816a3281d929978e9a76807b35fe4280643b5fd4a4d98e63` declares `name: @lykn/htmx` and `exports: ./mod.js`; recursive `diff -qr` against the generated staged `target/lykn/dist/htmx` package returned no differences.
- Consumer member config `consumer/deno.json` SHA-256 `b9fc3e5a7426744abac53907941e9299b4d1192188b6af15cc9500e5c252226b` names the consumer. Consumer Lykn source `main.lykn` SHA-256 `da42f97287c05d1f74a3d2c41d40328d912b572b8520437e778a553ea938308b` imports bare `@lykn/htmx` default and named exports; emitted `main.js` SHA-256 `b6c661ec3d5b03904bee965a50d56a0556aa4dd7465631ebdf23657a5fad66f9` retains those bare imports. Neither config contains an imports alias.
- Pinned Deno run from consumer cwd, as recorded by CC: `deno run --config ../deno.json --lock=../deno.lock main.js`; exit 0, no permission grants. Output confirms default/named identity, cold import without document/global, version `4.0.2`, and expected selected methods. `../deno.lock` did not materialize because the actual package graph was local only; no `--no-lock` used and no lock fabricated.

## Disposition

This corrects the prior direct-file alias gap: the literal Deno workspace consumer resolves the staged package by its actual declared name and root exports, then executes the staged module graph. It verifies the cold module/package contract for this selected consumer. It remains separate from a browser runtime start and from candidate IIFE browser proof. The ESM workspace package is an exact copy of the staged dist output; no source-tree mutation or fake resolver was involved.
