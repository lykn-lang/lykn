# S03 iteration 05 · frozen reconstruction

Sol 6.1 High CDC accepted Luna 6 High CC's bounded repair on compiler
`codex/p03-a14-s03-producer-boundaries` at
`725bccc49662be97db99134b0ba5cfd7f06dc806`, based on `db0b325e`.
The paired Book stayed at `c4db3d1`. This closes the
[frozen type-test finding](../restart-reconstruction/README.md#frozen-profile).
Slice 03 remains open.

## What the compiler can rely on

The Book captures a host property once. The test below checks the type
of that same capture and excludes NaN before constructing a fresh case.

```lisp
(and (= (js:typeof candidate) "number") (= candidate candidate))
```

The frozen producer used to stop at every macro call. The shared checker
now recognises the compiler's registered one-argument `js:typeof` when
both that call and the generated `typeof` operator are unambiguous.
It still checks the operand. A write to a known frozen case or a nested
user macro still fails. [Replaying the original probe](profile-current.log)
also distinguishes the independent L2 restriction on standalone macro
calls in a generic module. That restriction still applies.

The same identity check protects ordinary reconstruction. Before the
repair, a user macro named `typeof` could turn the type test into an
identity operation. The string `"number"` then compared equal to itself
and supplied false evidence for a numeric field. A replacement registration
could also produce false evidence. Both now fail before typed construction.
There is no syntax, public export or native analysis change.

## Verification

- [Independent replay and commands](cdc/README.md) cover 21 controls ×
  two profiles × two public entry points on each revision. These 84
  observations per revision include expected diagnostic paths and four
  inherited v1 runtime failures for locally bound aliases. See
  [before](cdc/baseline-full-observations.json) and [after](cdc/final-observations.json).
  The genuine frozen object prints `true object`. Reset restores the built-in.
- [Book comparison](cdc/book/verify-book.lykn) went from 40 executions
  and eight rejections to 48 exact outputs across six inputs, two profiles
  and four routes. Native checked and stripped serve as controls.
  The [first docs invocation](fences-initial.log) used a detached binary
  without its compiler configuration. The same binary in its compiler
  checkout [passed 24 enabled fences](fences.log), with four explicit skips.
  Use the [paired commands](../book-restart.md) with the new CLI.
- [Minified browser probe](bundle/README.md) under Deno went from
  [four macro rejections](bundle/baseline.log) to [three correct outputs
  and one specific write diagnostic](bundle/candidate.log). This exercises
  the classic bundle. UI navigation remains unverified.
- The retained [108 reconstruction checks](../restart-reconstruction/verification-final-corrected-oracles.log)
  and [120 boundary observations](../restart-boundary-replay.log) matched
  their logs byte for byte. The 380-row [S01 replay](../restart-s01/observations.json.gz)
  matched the decompressed transfer record exactly. Against the historical
  S01 originals there are still 28 diagnostic changes and seven stack path
  differences. The original assertion count and S02 matrix remain separate.
- Fresh build, dist and native materialization matched the tracked checker.
  [Full make check](make-check.log.gz) passed, including 1,414 native library
  tests, 1,877 Deno tests and 495 documentation tests. The isolated checkout
  received the last lexical-shadow test during the Rust build before JS
  discovery. Its final diff matched the reviewed and committed diff.
  The post-commit cited-path check passed on 66 documents.
- With Deno 2.7.7 first on PATH, run `bin/lykn build --browser` and
  `make bundle-size-check`. [Gzip size](bundle/size-final.log) rose from
  [102,509](../restart-reconstruction/browser-size-final.log) to 102,627 bytes,
  leaving 7,965 bytes under the temporary 108 KiB cap. The size tool's
  historical baseline is 27,906. The existing astring condition warning remains.
  The fresh release CLI reproduced the tested bundle and its four outcomes
  byte for byte.

| Artifact | SHA-256 |
| --- | --- |
| Release-mode CLI | `429cb02fe06f246d7582eff1d486ed3229324a0ceb2ea28e47281255e2f96835` |
| Baseline IIFE | `7b70d87a360a9f00d4cbd2a4ff33888857c55ad142eb14c9cb7e60bcde938f09` |
| Candidate IIFE | `9563adb3435f8e177a392d5ceba28434d3f2f39d4d042ca48833baaae9e700e2` |

The [native opaque-child finding](../native-frozen-wrapper.md) remains
open. Retain the S02 replay and outstanding composition checks before
considering promotion.
