# First L2 browser measurement

Measured on 2026-12-21, with the first working Public construction
checkpoint based on L1 `06cc2343` and the cap commit `301b1d54`.
The measured working-tree `expander-core.js` and its embedded mirror
compare byte-for-byte, SHA-256
`7c739ec47621241e63d81db7a7c3abade1915519c5407dbb924dc51455e1f6e6`.

Use the unchanged `make bundle-size-check` recipe, with the full
browser entry point, locked esbuild 0.27.4, astring 1.9.0 and the
CI-pinned Deno 2.7.7 on Apple arm64. The historical control was
27,906 bytes. This is a local measurement with the CI tool version.

| Input | Raw bytes | Minified bytes | Gzip bytes |
| --- | ---: | ---: | ---: |
| L1 | 694,198 | 319,335 | 92,144 |
| First Public L2 checkpoint | 704,274 | 324,471 | 93,629 |
| Difference | 10,076 | 5,136 | 1,485 |

The measured build passes the 96 KiB cap with **4,675 bytes left**.
The focused Public tests reported 14 passes. The arbiter separately
replayed 37 sources across strict Public and browser. The positive
Book fences and explicit dynamic and singleton controls ran.
Two namespace forms, a bare `Option` and `(get Option "Some")`,
compiled and then failed at runtime. Those are open C1 correctness
checks. The measurement records browser size and the first executable
construction examples. Independent acceptance of the complete pair
requires the fixed escape controls and native replay.
