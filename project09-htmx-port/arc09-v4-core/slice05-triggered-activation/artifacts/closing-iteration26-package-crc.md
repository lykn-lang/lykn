# Independent package and cold-consumer receipt

## Inputs and package binding

- Evidence root: `/private/tmp/lykn-p09-s05-closing-gates26.huFdyvut/package`.
- Source worktree HEAD/tree read-only: `548ed71f4a01397b60f571ee149e630e7ad18c0e` / `826ebb44da7b23632de0685918973bc3211a09f8`.
- All 19 staged candidate files passed `shasum -a 256 -c candidate-tree.sha256`. Manifest SHA-256: `3aee9c0ff6edc0ea6ef55ce1e3497bd5ce6e91f1be7304f116f73c018a208e52`.
- Saved preimage comparison reports the 18 package content files matching and only `candidate/.build-stamp` differing. The staged stamp is 10 bytes, SHA-256 `1dc4244e51252ea7b2d5b57da49de032defe6e4097855872b8271f205557ff54`; this is recorded as expected build metadata difference, not package source content.
- Product README and LICENSE are in `candidate/` (SHA-256 `d395ca7f7d58cf02b51d56bf9c0832fbb0d98dab451e6f5ee818e3838fcd89f6` and `1785d37bf4bf571b303bc1ee39288c7aac7acf4c1a09e4a759ee932efb5db160`). No `UPSTREAM` file is included in the staged product.
- `consumer/inputs-outputs.sha256` (SHA-256 `133995131f9621e0aa47aacbd86c2d8f6147b080b019df82eca4b379d02aab9e`) passed all seven entries.

## Independent cold consumer runs

Both runs used a newly created `/private/tmp/lykn-p09-s05-cc26-independent-cold/deno-dir`, cwd `/private/tmp/lykn-p09-s05-closing-gates26.huFdyvut/package/consumer`, and pinned Deno 2.9.6 at `/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno`.

Exact positive argv:

```text
/private/tmp/lykn-p09-s05-tool-recovery.upHlHjeZ/deno run --cached-only --frozen --lock ./consumer.lock --config ./deno.json target/lykn/consumer.js
```

Exit 0. Stdout SHA-256 `9a9ce1ee9d031665a1bda77eab039bbe7100115fc6ed6a20385662030e6be855`, byte-identical to the recorded consumer output; stderr empty. The emitted checks confirmed the default and named package roots are the same, version `4.0.2`, no document/window/global `htmx`, and no public `makeRequestQueue` or `parseTriggerSpecs` root property.

Exact private-export negative argv was identical except the entry was `target/lykn/private-parser.js`.

Exit 1. Stdout empty. Stderr SHA-256 `8ac2ca08cd224cd4070db32c88307af7c507b0abfa7013f3a62cf649c795d045`; Deno reports `Unknown export './v4-triggers.js' for '@lykn/htmx'` and lists only `.`. This verifies the specific private subpath rejection through the package export map.

No `consumer.lock` existed before or after these runs. Therefore this is not a lock-file integrity claim. The runs were cold with respect to the fresh DENO_DIR and used `--cached-only`; they did not fetch remote modules or use DOM/browser behavior. Positive and negative stdout/stderr/exit files are preserved in this directory. No source or staged product files were modified by these checks.
