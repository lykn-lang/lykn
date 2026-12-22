# Slice 02 ledger

| Claim | Evidence | State |
| --- | --- | --- |
| Entry | Operator authorization, compiler base `b6f4a512`, Book base `08118b45` | Recorded |
| Baseline | Promoted nested, guard and once-only behavior, plus retained Slice 01 controls | [Preflight](artifacts/preflight.md) and [implementation checkpoint](artifacts/nested-checkpoint.md) recorded |
| Nested evidence and row coverage | Native, Public and browser replay, including product and recursion, wrong owners, unknown host fallback, and literal residuals | Verified at compiler `09e7f233` |
| Guard fallthrough and effects | Partial rows, pure and opaque guards, captured primitives, stale references, and both producer profiles | [Independently accepted](cdc-verification.md) in the reviewed local envelope |
| Book | Actual fences, HTML and EPUB, in-app lesson link | Verified at Book `92919b4` |
| Composition | Native check and checked/stripped modes, two stage replays, classic browser, retained Slice 01, and full `make check` | [Verification receipt](artifacts/verification-receipt.md) recorded |
| Browser size | Pinned 100,530 gzip bytes in both final runs | [Passed](artifacts/browser-size-close.md) under the approved 110,592-byte cap with 10,062 bytes of headroom |

The [private close](closing-report.md) records the compiler and Book candidates. Promotion has a separate approval gate.
