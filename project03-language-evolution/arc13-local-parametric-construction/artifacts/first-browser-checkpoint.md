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

## Integrated C1 follow-up

The follow-up compiled the native binary and built the current Public
packages with the real CLI. Repeating all 37 sources across native
check, native checked and stripped emission, strict Public and
browser gave 185 passing route observations. The two namespace forms
and a direct constructor alias now report errors instead of escaping
the checker. Mixed ordinary destructuring and a shadowed `bind`
retain their behavior. The paired Book fence tests passed five blocks
in §10.2 and nine in §10.8. The separate replay executed the new
examples and exercised the deliberately skipped errors.

This follow-up is evidence of the working construction scope. Nested
instances, joins, local callable contexts and final independent
verification remain open.

## C2 follow-up

After fixing partial branch merging and evidence invalidation, the
arbiter replayed 53 sources across all five semantic routes with
265 passing observations. The actual classic script agreed with the
browser module for 53 cases in Deno. It exercises the bundled API
and execution. DOM startup has its own behavior.

The corrected Public C2 build measured 94,724 gzip bytes under the
unchanged recipe, with 3,580 bytes left. The replay covered nested
and recursive fields, complementary constructor branches, conflicts,
legacy mixed branches and writes through both explicit mutation and
an opaque call. Literal reachability and the original matrix have
additional independent controls. C3 and the final size gate remain open.
