# S05 delivery refresh after source return 01: independent CRC

## Package identity and delta

- Frozen source: branch `codex/project09-arc09-core`, commit `c7c7064e8c9e46f604854c210be465c3cc801176`, tree `c314fa09092d44fdb28cd3c33478f8e367297f10`.
- Refreshed staged package: `/private/tmp/lykn-p09-s05-stage02.n5yxcFXR/candidate`. Its 19-entry `candidate-tree.sha256` has SHA-256 `eceb8af23dcaf001940fcd46e1383b28f12fbeed95e8fd8cf95dbfc4485b6e83`; independent `shasum -a 256 -c candidate-tree.sha256` exited 0 with all entries OK. The checked manifest stdout is SHA-256 `48acd462a8742942a7bea5d7ba656e8fcff57308e677649ae192daa51bbbdf7f`; stderr is empty.
- Compared with the pre-return01 staged candidate, exactly two of the 19 physical files differ: `v4-runtime.js` and hidden `.build-stamp`. All other 17 files, including parser, package and Deno descriptors, declarations, README and license, are byte-identical. The new runtime SHA-256 is `8a1bc2cae14ad803daf2c1296fab24b72aee9b80d285e54fc918d57758fc8ed8`; the new 10-byte `.build-stamp` SHA-256 is `3805086465d6d605a2e0c3eeb2cfe17233c93dfad9eed0d951c49bbbde5cce8f`.
- The refreshed candidate is byte-identical to source `target/lykn/dist/htmx`. Its runtime also matches source `target/lykn/build/htmx/v4-runtime.js`. Current source runtime is SHA-256 `53d987f72e22210f05ffd703f8db3eb9153961437ac0a79f75319364f90a5cde`. This binds the refreshed package to the reviewed c7 source without extending the source diff.

## Classic artifact

- The retained actual `classic.js` is SHA-256 `1fe717fb31a862946855f5f55af7e3f338d87b5cb311f3f5947467f4078f7296`. Its first line is the IIFE wrapper `(() => {`; the pinned Deno search for top-level `import`/`export` declarations returned no matches (exit 1). The retained bundle stderr SHA-256 is `93472234942db83883621715073a5436fe635656aea31a3218fc750875a80441`; it reports the experimental bundle warning and six modules. Bundle stdout is empty. This CRC inspected the retained artifact and did not rerun the bundler.

## Independent fresh-cache package-name consumer

I copied the refreshed candidate byte-for-byte into `/private/tmp/v4-a09-s05-delivery-return01-crc/consumer/target/packages/htmx`. The four actual consumer inputs (`consumer.lykn`, `prestate.lykn`, `private-parser.lykn`, `deno.json`) and three compiled JS consumer inputs are byte-identical to the prior retained consumer. No Lykn recompile was needed.

Using the pinned Deno 2.9.6 executable `/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno` (SHA-256 `b3ac3bd206e48c26026cadd80c1367e96c149f9c66130952382a642b09fa8a71`), cwd `/private/tmp/v4-a09-s05-delivery-return01-crc/consumer`, and fresh `DENO_DIR=/private/tmp/v4-a09-s05-delivery-return01-crc/consumer-deno-dir`, I ran:

```text
/private/tmp/lykn-p09-s01-tools.ehSZ5Z/deno run --cached-only --frozen --lock ./consumer.lock --config ./deno.json ./target/lykn/consumer.js
```

It exited 0. The actual output is unchanged: version `4.0.2`; default and named imports resolve to the same root; `document` and `window` remain undefined before and after import; no global `htmx` is installed; and `makeRequestQueue`/`parseTriggerSpecs` are absent from the root. Retained output SHA-256 is `9a9ce1ee9d031665a1bda77eab039bbe7100115fc6ed6a20385662030e6be855`; stderr is empty.

## Limits

Neither requested `bundle.lock` nor `consumer.lock` materialized, including in this fresh consumer run. I make no lock digest/integrity claim. The new delivery delta does not change the prior negative private-subpath result, but this CRC did not rerun that negative case and does not claim a new result for it. Runtime/parser declaration files remain unchanged re-export stubs; this is not a typing review. This check does not exercise browser startup or application behavior and closes no RF row.
