# Root in-app browser receipt

2026-12-14. Observer: root coordinator context, independently of Luna CC.
Actual ChatGPT in-app background browser tab 64 navigated to
`http://127.0.0.1:8765/`. The title was `Lykn browser exhaustiveness receipt`;
the accessibility tree showed heading `Browser compiler matrix receipt` and
the following complete 23-case visible receipt. No DOM injection or alternate
browser engine was used.

| Frozen case | Observed visible outcome |
| --- | --- |
| top-complete | `empty` |
| top-missing | `THREW: match: no matching pattern` |
| function-return-complete | `empty` |
| function-return-missing | `THREW: match: no matching pattern` |
| function-statement-complete | `empty` |
| function-statement-missing | `THREW: match: no matching pattern` |
| bind-complete | `empty` |
| bind-missing | `THREW: match: no matching pattern` |
| call-complete | `empty` |
| call-missing | `THREW: match: no matching pattern` |
| nested-complete | `warm` |
| nested-missing | `THREW: match: no matching pattern` |
| guard-only | `THREW: match: no matching pattern` |
| guard-fallback | `fallback` |
| duplicate | `first` |
| boolean-literals | `true` |
| boolean-wildcard | `other` |
| number-literals | `two` |
| number-wildcard | `other` |
| string-literals | `two` |
| string-wildcard | `other` |
| structural-only | `THREW: match: no matching pattern` |
| structural-wildcard | `other` |

All 23 observed cases matched the declared oracle: fifteen successful
executions and eight expected fallback throws. The page's compiled Lykn driver
invoked the actual production IIFE's global `lykn.run` on each frozen source,
forwarded to the real console while recording its values, and recorded real
exceptions. The native compiler compiled the driver; the browser compiler
compiled and executed the fixture sources. This distinction is material.

Root independently checked the served bytes after browser observation:

```sh
curl --fail --silent --show-error http://127.0.0.1:8765/lykn-browser.js | shasum -a 256
curl --fail --silent --show-error http://127.0.0.1:8765/driver.js | shasum -a 256
```

Both routes exited 0. SHA-256 values:

- Browser bundle: `241a0adc2cdef59f9ec041a245a92baecc8ac615f27290d403ab6743ed47cc6e`.
- Compiled Lykn driver: `05710ea41240899f0056b8d4bbb65a696a126ceb052bf8ea446b117e50a1a4af`.

CDC independently obtained those same HTTP hashes before the browser run. The
retained artifact homes are `target/cc/browser/bundle/lykn-browser.js` and
`target/cc/browser/driver.js` under the clean pinned task source home
`/private/tmp/lykn-project11-exhaustiveness`, branch
`codex/project11-exhaustiveness-audit`, source commit
`904b13a5a8564793f2c248461407a534db5e0a64`.
The frozen fixture manifest SHA-256 is
`5cdfb9537a4abf8b0bd12ef50e0eda183d8b3d5ba97be23bfe04a9cb9dc87dc8`.

Limits: one actual in-app browser engine and local HTTP page, using the real
bundle's ordinary evaluation behavior. This is no CSP guarantee, cross-browser
matrix, published package or remote deployment claim. Expected throws are
observed compiler-runtime behavior, not failures of the browser receipt.
