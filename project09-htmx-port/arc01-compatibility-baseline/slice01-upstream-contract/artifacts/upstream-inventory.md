# Upstream inventory, first pass

2026-12-13. Read-only source inspection for Arc01 Slice01. Core is
[htmx 2.0.11 at fa978b24e75fb03c137bf2cdae4fef0e711cf8a1](https://github.com/bigskysoftware/htmx/tree/fa978b24e75fb03c137bf2cdae4fef0e711cf8a1).
SSE is the official [2.2.4 package archive](https://registry.npmjs.org/htmx-ext-sse/-/htmx-ext-sse-2.2.4.tgz).
Lykn 0.6.x was inspected at `2d0470ea3ecddfe63bad77eeb062815021bf7314` and
an early downstream application using htmx 2.0.8 and SSE 2.2.4.

## Source receipt

| Observed input | SHA-256 |
| --- | --- |
| Core `src/htmx.js` | `30612ca7e3d3baf407481f1798281c4481dcb93390a9722d328ce07290250426` |
| Core `dist/htmx.min.js` | `d6fdc75f204e6bdefa99b69bf1e6d4ac69b8a364f77929f45c13476b4000f717` |
| Core `LICENSE` | `d3d2456f76414f2456104660ebd65aff1c04cd7966b942bdabd63f3cdb316a38` |
| Core `package.json` | `bb15d62977424001d4f514135e59bd2db8966e1e6fbb0b268a401e679925b2f2` |
| Core `test/index.html` | `1c0b1622d9eb8cbb3ecd63fb694631971e8d9de2ad5b7e33e99c61eafef7e7c6` |
| Core `web-test-runner.config.mjs` | `9bf45282c0a64b96035fd758355d6af6decba96a8bbd6cee0fdbaf7ceb9a90fa` |
| Official SSE archive | `90b46f5ab915ba2f64e6348448c8dba509277a47e15c125ffb65754eb4f6b5dc` |
| SSE `sse.js` and `dist/sse.js` | `3b5992a541619babefc4c169505af474df5c3039da51e59b96ccf9241ecd61d2` |
| SSE `LICENSE` | `a17d224ce9afdc21ec9491b76a2f5d036d19aa641ac4f85ca29c21f9f7e54fdf` |
| SSE `package.json` | `2bdc5206df4fa0b782461819fe86f221357f96c8f9f07e56d0737e7b199e11a4` |
| Downstream application's core 2.0.8 script | `22283ef68cb7545914f0a88a1bdedc7256a703d1d580c1d255217d0a50d31313` |

The GitHub [recursive tree response](https://api.github.com/repos/bigskysoftware/htmx/git/trees/fa978b24e75fb03c137bf2cdae4fef0e711cf8a1?recursive=1)
reported `truncated: false`. The two SSE package script paths have identical
bytes. Direct `cmp` matched the package distribution script and license against
the downstream application's checked-in copies. The full source archive timed out in transit.
Individual immutable files and the tree listing supplied this receipt.

## Inventory map

| Surface | First-pass source and oracle locations | Completion work |
| --- | --- | --- |
| Markup and request construction | 36 `hx-*.md` attribute docs and 33 JS files under `test/attributes/`. Explicit fixtures for modifiers, inheritance, sync, request encoding and OOB controls. | Map each attribute, alias, modifier, default and cross-feature interaction. An attribute doc and a test file need separate case-level accounting. |
| Core JS, configuration and lifecycle | `src/htmx.js` declares the JS API, config, extension interface, startup and popstate hook. The tree has 17 JS files under `test/core/`, including API, events, headers, extensions, security, validation, shadow DOM and regressions. | Reconcile exports with docs and declarations, separate extension API from private hooks, enumerate outcome assertions and missing runtime cases. |
| Test runners and manual cases | `web-test-runner.config.mjs` loads both JS file families through recursive globs. `test/index.html` is the separate browser entrypoint. The tree contains 68 HTML files under `test/manual/`, including supporting pages and fixtures. | Map executable test cases and their control inputs, identify referenced fixture pages and account for runners, skips and platform-specific cases. File counts are raw source denominators. |
| Browser distributions | Core tree exposes classic JS, minified and gzip forms, ESM, AMD, CJS and an ESM declaration file. SSE distribution has classic JS, minified/gzip and ESM forms. | Finish checksums and correlate each form and startup shape with the selected Lykn delivery contract. |
| SSE extension and downstream application | Official script registers through `defineExtension`, provides the EventSource factory, discovers `sse-connect` and `sse-swap`, attaches `sse:` triggers, and emits open/error/message/close lifecycle events. downstream application uses named auth-end and the corresponding lifecycle and swap hooks on protected pages. | Map cleanup, retry, close, cancellation, reconnect and late swaps through real streams. Separate the downstream application's pinned 2.0.8 behavior from the upstream 2.0.11 comparison. |

This is source and artifact evidence. The individual upstream cases, remaining
distribution digests, public surface matrix and runnable reference baseline
are still open. HC-01 through HC-04 remain open pending the completed inventory
and independent review. The real package gate is Arc01 Slice02 work.
