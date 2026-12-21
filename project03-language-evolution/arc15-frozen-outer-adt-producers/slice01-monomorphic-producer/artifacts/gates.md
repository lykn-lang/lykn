# F1.1 final gate receipt

2026-12-21. Private compiler `e286159c1467e76f706764788be8a72add3c7a8c`
and Book `68939ec3055381eb5b3459dbe4bca78df8f87fe3`.
Baseline compiler `c11e41bf88dc3ad737304cb107819621aca9a437`.
The tested final executable SHA-256 is
`a449a352a8ae55ab89e2fc0cd34c0b1b0ced9469691e8c39ea0865e7020be4a1`.
The full-gate binary matches the isolated independent binary.

| Gate | Actual result |
| --- | --- |
| Full compiler check | `make check` exited 0 on `e286159c` with loopback available for the existing scoped-network test. Build, Clippy, formatting, Lykn lint, Rust tests, 1,855 JS/Lykn tests with 121 steps and 495 documentation tests all passed. |
| Compiler profile and artifact boundary | Native check and stdout compile accept the exact selection pair. Ordinary `--output` is rejected for the selected profile and leaves the existing default output byte-identical. Native checked and stripped candidate outputs freeze the selected case. `lykn dist` staged all five packages. |
| Independent behavior and byte controls | [270/270 route observations](../cdc-verification.md), 224 executed programs and 108/108 fresh-process default-byte comparisons. All 164 fingerprinted inputs remained unchanged. |
| Embedded route | With a fresh cache root, a genuine default macro program compiled, created 41 embedded files and ran. The trial compiled a direct local module in that same cache and explicitly rejected the macro invocation. Repeating the default macro compile produced identical bytes. |
| Classic browser and rendered Book | The actual classic browser script ran the Book lesson in the in-app browser as writable → frozen → writable with the exact displayed results. The final compiler rebuilt a byte-identical browser artifact, SHA-256 `b4a39e4f288b76bc5d7cb1819feca83dc87a45d268957ea73a6c63d3c1081d1b`. Verified the Book cross-link destination, final commands and outputs in the in-app browser. |
| Paired Book | Seven default fences passed with one deliberate skip. The exact new fence reproduced its displayed outputs under native checked/stripped, strict Public and browser API. The targeted static write was rejected in both native emission modes. Fifteen Book tool tests passed; mdBook 0.5.4 and mdbook-epub 0.5.4 rendered HTML and EPUB and archive integrity passed. |

The [replay](replay/README.md) preserves the exact Book extraction and
browser fixture along with independent source drivers and observations.
Native and staged JS default products for the Book matched the previous
release byte for byte in fresh process comparison.

## Browser budget

The full DD-37 recipe ran with the CI-pinned Deno 2.7.7. The release
baseline was 95,848 bytes gzip. The first working browser scope measured
97,534 bytes. The final pin measured **97,948 bytes**, leaving **356
bytes** under the temporary 96 KiB (98,304-byte) cap.

## Corrections and environment

The first full compiler check found five test callers still using the old
analysis helper signature. `039f2fb6` updates those test callers. The
expanded independent review then found one native lexical scope flaw in
both directions. `e286159c` keeps the frozen-owner and namespace-alias
facts in the correct scope and adds both regression tests. Retain the
[rejected-pin review](replay/independent/rejected-2dc2e057.md).

The corrected full check initially stopped when the existing scoped-network
test tried to open its actual localhost listener. The full rerun with normal
loopback access passed using the same source and original Deno grants.
The EPUB renderer fetched the existing Creative Commons badge. Its Mermaid
preprocessor emitted the same mdBook version warning as the prior pair.
