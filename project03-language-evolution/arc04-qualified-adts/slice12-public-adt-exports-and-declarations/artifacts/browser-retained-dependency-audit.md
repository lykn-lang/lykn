# Browser compiler retained dependencies and proposed next experiment

2026-12-17. Slice 12, PE-05. The implementation
proposal awaits operator approval. All compiler and Book work stays private.

The historical measurements below use the 80 KiB cap. The
[subsequent policy decision](../slice-plan.md#private-verification)
set a 90 KiB cap and records the passing local gate.

## Matched builds

| Source | Raw bytes | Minified bytes | Gzip bytes | Against 81,920-byte cap |
| --- | ---: | ---: | ---: | ---: |
| Release ancestor `22c7a070` | 594,941 | 276,567 | 79,132 | 2,788 under |
| Slice 11 replay, D11 `972b49f2` | 638,476 | 295,978 | 84,789 | 2,869 over |
| Verified Slice 12 `e1fc54a0` | 647,329 | 299,897 | 85,902 | **3,982 over** |

The unchanged `make bundle-size-check` ran on each exact Git tree with
Deno 2.7.7, locked esbuild 0.27.4 and astring 1.9.0 on Apple arm64. The
historical DD-37 control measured 27,906 gzip bytes. Slice 11 added
5,657 gzip bytes over the release ancestor, and Slice 12 added 1,113
over D11. Each total is the compressed size of the whole bundle.

A second run with only esbuild's `metafile` option enabled reproduced
all three measured sizes. It attributes 23,167 of the 23,330 new
minified bytes from release to Slice 12 to four shared modules.
Attribution is the input's contribution to minified output and does
not measure how many gzip bytes would disappear with a change.

| Shared module | Release | D11 | Slice 12 | Increase from release |
| --- | ---: | ---: | ---: | ---: |
| `surface-type-context.js` | 5,550 | 14,266 | 17,620 | 12,070 |
| `classifier.js` | 31,340 | 35,938 | 36,451 | 5,111 |
| `surface-helpers.js` | 37,380 | 41,297 | 41,282 | 3,902 |
| `expander-core.js` | 49,420 | 51,474 | 51,504 | 2,084 |

These were the only changed source inputs in the retained graph between
release and Slice 12. The type context also accounts for 3,354 of the
3,919 minified bytes added between D11 and Slice 12. The first two
[isolated D11 treatments](../../slice11-local-qualified-nominal-activation/artifacts/d12-browser-size-experiments.md)
already narrowed the options. Sharing request settlement added 72 gzip
bytes. Sharing nominal check builders added 67 and let an ordinary Source
function named `get` capture a nominal membership read.

## What the browser actually keeps

| Area | Retained evidence on Slice 12 | Consequence |
| --- | --- | --- |
| Deno macro loading and private host invocation | Neither `macro-imports-deno.js` nor `host-invocation.js` enters the measured graph. There is no retained `node:path` shim, filesystem loader or process dependency. | The two browser substitutions in `scripts/bundle-size.js` already cut those paths. |
| Browser adapters | `expander-browser.js` contributes 702 minified bytes, `host-invocation-browser.js` 50, and DOM startup 330. The shared host-kernel and host-role modules contribute 1,914 and 618. | The small adapters implement observable behavior. Shared materialization provides real protected binding and Reflect lowering. The graph gives no evidence of a host-only cut that closes the gap. |
| JS generation | Astring contributes 15,837 minified bytes at all three pins. It is the sole external package in the 34-input graph. | The writer and inline macro compiler use it. Changing the dependency would carry a larger compatibility burden and does not explain the regression. |
| ICU and binding projection | The ICU parser contributes 5,071 minified bytes. Binding projection, source binding transport and protected host code are retained. | ICU powers templates. Strict expansion and formals really use the projection and writer registration. A comment calling part of that machinery dormant is insufficient evidence for removal. |
| Prepared-unit inspection | The bundle retains `inspectRequest`, `inspectRequests`, and `inspectOwnedCase` on the type-context object. The census finds their callers in `test/forms/surface-type-context.test.js`; actual expansion consumes other context methods and the underlying facts. | This is a bounded candidate for removing inspection code from the IIFE while preserving the internal prepared-unit view. Its recoverable gzip size is unknown. |

The meter bundles `packages/browser/mod.js` as global `lykn`. It
substitutes the two adapters only for the exact browser compiler and
shared writer importers. The ordinary ESM compiler and the relocated
staged workspace use configured module imports. Existing browser-labelled
Deno tests on those paths therefore cover a different import graph.
Cold embedded Public expansion is another real route and needs a fresh
materialization proof when its mirror changes.

The actual `lykn build --browser` on Slice 12 produced the same minified
bytes as the meter (SHA-256
`72cce446a01c281a1f5632f029e630ffae7baa89582e2f92299f67d937f660ad`).
A Lykn-authored check executed the measured IIFE in Deno. Strict arithmetic,
lax kernel evaluation, ICU rendering, an inline macro, macro persistence
between calls, and relative external macro rejection all produced the
expected results. Its compiled public ADT module ran in the real consumer,
which printed `9 Rejected`. This check did not run a browser DOM or use
HTTP loading. The existing staged browser ESM imports `@lykn/lang`
while the generated browser manifest lists only astring. Whole-workspace
resolution supplies the missing context during its test. Standalone
automatic dependency resolution was not exercised and is a separate
packaging question.

## Proposed implementation plan for approval

1. Freeze the exact Slice 12 control and use the real shipping paths.
   Establish a small real browser fixture served over local HTTP before
   treating any result as a browser-compatible size win. Compare the exact
   measured and CLI IIFEs. Cover synchronous compile and run separately
   from compiled ESM execution. Exercise strict and lax `load` with real
   files, HTTP failure, and automatic script handling on both sides of
   DOM readiness. Check document ordering and continuation after a failed
   element. Keep the existing configured Deno, installed producer and
   relocated staging checks as separate evidence.
2. Try one inspection-only change in an isolated copy of `e1fc54a0`.
   Seek a static module boundary so only the inspection path imports
   the three methods. A runtime option alone can leave both paths
   bundled. Keep one shared expansion and resolution path. Preserve the existing
   prepared-unit API, sealed snapshots, owner and case identity,
   timing, diagnostics and canonical/embedded mirror parity. Verify
   both the disappearance from the IIFE and the unchanged internal view.
   Measure the complete gzip gate against the untouched control twice,
   with the same tools and recipe. Keep a candidate only if it yields
   a reproducible whole-bundle reduction with equivalent behavior. If
   the separation creates broad plumbing or scope changes, stop and
   bring back the evidence. There is no measured saving yet.
3. If a gap remains, scope a separate experiment around the shared
   nominal and export-planning representation. Start with the overlap
   in `surface-type-context.js::activateQualifiedDeclarations` between name
   claim validation and v1 alias emission. Determine whether exact owner handles,
   physical name claims, and v1 binding names can be planned once and
   reused without enlarging emitted scaffolding. Keep this experiment
   separate from the inspection pilot and bring its design and control
   to the operator before changing that path. Slice 12 added 1,113 gzip
   bytes over D11, so removing its entire net increase would still
   leave 2,869 to recover from the earlier growth.

The verification matrix for a candidate includes checked and stripped
native parity controls, Public and exact browser IIFE compilation,
native-kernel JavaScript writing, and cold embedded materialization.
Use the real factory and zero-field exports, token and exact escaped
name claims, macro-produced requests, legacy exports and collision
diagnostics. Retain the prior `get` shadowing witness, the getter and
guard-order cases, formal iterator close and protected-host controls.
Run the real package build and dist and canonical compiler checks
before accepting a composed candidate. Verify the size on the pinned CI
platform before closing PE-05 and use the cap recorded in the slice plan.
The paired Book stays at the verified public contract. These experiments
must preserve that contract. Coordinate and independently verify with
Sol 6.1 High and implement with Luna 6 High. Use no Python. Promotion
remains held separately.

## Reproduction and receipts

- Exact pins: release `22c7a0707025fe97b8d7dc5dbedd6f54acf18da2`,
  D11 `972b49f2068d32a1d70376582dd60bb5bd279ef9`, Slice 12
  `e1fc54a026d6e20a52130be2eff99ae70ae7bc83`. Slice 12 tree
  `417ca9ef0086b8997eb7d281a88d9b331f59d598`.
- The meter script is identical across the three exact pins (SHA-256
  `c1db7a291dfa3f7214510495919b8ab842c75af77fe7d455045e5a62e99ceff6`).
  Run it normally at each pin. For attribution, evaluate the exact
  esbuild import and shared options from the meter while working in
  that source tree, then build both `minify` settings with
  `metafile: true`. Use Deno's same `CompressionStream("gzip")`
  and sum `metafile.outputs[].inputs[*].bytesInOutput` by input.
- Raw gate logs, metadata, the exact IIFE and Lykn-only smoke source
  are in `/private/tmp/lykn-s12-retention.XCH1rYt4` for this run. The
  independent Sol route review is in `/private/tmp/lykn-s12-retention-sol`.
  Those scratch receipts supplement the measured facts and reproduction
  procedure above. Compiler, Book and cap were untouched during the audit.
