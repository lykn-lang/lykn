# Slice05 closing iteration26 evidence

This CDC receipt records the actual checks on clean source `548ed71f4a01397b60f571ee149e630e7ad18c0e`, tree `826ebb44da7b23632de0685918973bc3211a09f8`. The later approved test correction and its full check have separate iteration27 evidence.

## Canonical Make

The actual `make check` completed with exit 2, session 30863. Full original streams are `fullmake/make-check.stdout` and `fullmake/make-check.stderr`. Their SHA256 values are respectively `98cfd42564a56a373a1cf9ca63aad5e26c6eaa91e62cc741b9eeb0bcb5967bdb` and `a1bed4f3fcf5076337f5659fc50310c7ce5574cd9cb8709bc6a45e6353d35812`.

Dependencies, committed citations (64 documents and 601 historical citations), release build, Clippy, formatting, syntax, source lint (313 files), Rust tests and Rust doctests passed. The JavaScript/Lykn suite reported 1788 passed (94 steps) and one failed. The existing host API test still expected four fields where the intentional runtime exposed six. The subsequent Make documentation-example target remained unrun. The raw failed source and normal emission are retained under `fullmake/failure-snapshot/`. The independent diagnosis is `fullmake/independent-api-test-finding.md`.

The invocation used recovered pinned Deno on PATH, normal contributor Cargo/native directories, an owned `fullmake/deno-cache`, and the exact accepted esbuild binary. No recipe stage was skipped. Source pin/status and tool/lock checks before and after remain in the fullmake directory.

## Actual staged package and cold consumers

Real `lykn dist` completed exit 0 using the preserved byte-identical real compiler. `package/candidate` is the actual staged htmx output. Its inventory has 19 files. Comparison with the accepted c7 package reported only the expected 10-byte timestamp `.build-stamp` difference. The 18 other payload, descriptor, root README and LICENSE files matched. The package carries the repository-root README and no UPSTREAM file. The separately changed library documents are captured in `source-docs/`.

The first bundle attempt failed at sandbox DNS resolution. Its original streams remain `package/bundle.*`. The identical approved retry, `package/bundle02.*`, completed exit 0. Its actual classic IIFE SHA256 is `1fe717fb31a862946855f5f55af7e3f338d87b5cb311f3f5947467f4078f7296`, byte-identical to c7. The actual existing esbuild 0.25.5 binary resolved into the owned cache and matched the accepted binary SHA256. The experimental bundle warning remains in stderr.

Four original consumer inputs were copied unchanged. Three actual Lykn compile calls produced the consumer, prestate and denied-private-parser outputs. The real pinned Deno positive cold consumer completed exit 0 with no added read/net/run permissions. Its stdout SHA256 is `9a9ce1ee9d031665a1bda77eab039bbe7100115fc6ed6a20385662030e6be855`. The actual private-subpath consumer completed the expected exit 1, with `Unknown export './v4-triggers.js' for '@lykn/htmx'`. The package descriptor exposes only `.`. Actual source/output hashes and original streams remain under `package/` and its consumer directory. No bundle or consumer lock file materialized, so this receipt makes no new dependency-integrity assertion for those absent files.

The independent cold replay receipt is preserved separately at `/private/tmp/lykn-p09-s05-cc26-independent-cold/independent-package-consumer-receipt.md`, SHA256 `890eb7492ebb0903d623604fd14e43e2f51939721a9057a570a0fc37d115ee66`. It independently checks the 19 package files and seven consumer input/output files, positive exit 0 and denied-private-subpath exit 1.

Two initial cmp commands used a mistyped source path and returned exit 2. Corrected exact quoted source paths returned cmp 0. These were invocation diagnostics, not package content mismatches. All original failed attempts are retained or disclosed in this record.

## Retention

The archive retains original source/test/Make/package/consumer streams and manifests, plus the implementer and independent cold-consumer records. Regenerable dependency caches and the copied real compiler binary are excluded by archive flags. Their verified identities and actual invocations remain in the receipts. Existing failed Make26 evidence remains failed when the separately approved test27 succeeds.
