# Actual native parser counterexample at0715

2026-12-17 CDC read-only check. Input is the frozen actual served0715 copy,
not modified or reconstructed JS. Source commit0715a43d229d6e2aceef736199876d878a801ab1;
observer SHA-256 `3da2132b4f2bd6c52b3889c88ee2918e3cd6cb3d502b3a9f2cbb22c6dd45cfd2`.

Native tool actually queried: esbuild0.25.5;
`/private/tmp/lykn-htmx-baseline.nAtBUK1S/bundler-preflight/deno-cache/dl/esbuild-0.25.5-1/esbuild-darwin-arm64`,
SHA-256 `58d144357454bca840167171380785b133b1e5e682d0c51afa8c80158bfd3f8a`.
Actual `--version` output0.25.5, exit0; native `--help` confirms multi-entry
outdir/outbase and format options. No npm install, authored parser or JS helper.

Cwd:
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/work/codex-home/worktrees/project09-arc09-core/0.6.x/target/lykn/arc09-s01/served-0715a43d`.

Actual invocation (all13 browser-chain JS inputs, no bundling/execution):

```text
/private/tmp/lykn-htmx-baseline.nAtBUK1S/bundler-preflight/deno-cache/dl/esbuild-0.25.5-1/esbuild-darwin-arm64 target/lykn/build/htmx-v4-example/observer.js target/lykn/build/htmx-v4-example/receipt-reader.js target/lykn/build/htmx-v4-example/candidate-classic-entry.js target/lykn/build/htmx-v4-example/candidate-esm-entry.js target/lykn/build/htmx-v4-example/upstream-classic-entry.js target/lykn/build/htmx-v4-example/upstream-esm-entry.js target/lykn/dist/htmx/mod.js target/lykn/dist/htmx/runtime.js target/lykn/dist/htmx/v4-runtime.js target/lykn/dist/htmx/browser.js target/lykn/arc09-s01/htmx-classic.js upstream/dist/htmx.js upstream/dist/htmx.esm.js --format=esm --outbase=. --outdir=/private/tmp/lykn-p09-a09-parse.fw9GCu/0715-output > /private/tmp/lykn-p09-a09-parse.fw9GCu/0715-parser.log 2>&1
```

Actual native process exit1. Raw stderr/stdout reports `Expected "finally" but
found "listenRuntime"`, observer.js561:2. Raw log SHA-256
`a2c4c17123ecb99fd15a3d363483b3a08c9ab90aa90cdd93d6ee2a94ccb28d16`.
This command failed; no claim that the whole chain passed. CRC independently
obtained pinned Deno2.9.6 syntax failure at observer602:14. Both identify the
actual malformed try/catch boundary. No browser, source change or product defect
is inferred. Parser outputs are never served; original input bytes stay intact.
