# Why the first green build was held

[Release](release-48c6660e.md) · [Initial baseline](s02e-baseline.md) · [Assignment](../slice02e-module-stored-calls/slice-plan.md)

## Earlier candidates

* The [first preview](s02e-preview.tar.gz) passed the 320-route population.
  It also checked unrelated uses of generic values and quoted data, and
  changed error order in native calls. The 1,560 older observations alone
  could not establish the new property. The packet retains the initial
  regression control, source patch, reports and the twelve admission cases.
* The [narrower preview](s02e-narrowing.tar.gz) retained those controls.
  Ten JS observations exposed differences in ordinary argument inference
  or function parameter shadowing. Two later in-progress patch captures
  (`review2`, `c2`) stopped at source/embedded disagreement, before
  executing the matrix. Neither is a test of a finished build.
* The [first freeze](s02e-match-hold.tar.gz) at patch SHA-256
  `ce5d5492ed1aad4864148d4122303c24bc4dac91f80924db1c28209fc42a7371`
  is named `final` inside this historical packet. The four-file change
  passed all previous populations with the quoted initializer delta
  explained below, the 545 Book examples and full build, lint and tests
  (2,470 Rust, 1,982 JS, 502 documentation, 115,683 gzip bytes).
  The following additional test falsified its lexical scope assumption.

## Change only the binding

```lisp
(type (Parcel T) (Wrap :T item))
(bind (:Parcel :string) packet (Parcel:Wrap "tea"))
(bind :number offset 2)
(bind (:function (:number) :number) step (fn (:number n) (+ n 2)))
(bind answer
  (? true 42
    (match packet ((Parcel:Wrap offset) (step offset)))))
```

The argument is the string in the matched parcel. The outer number
cannot justify it. Changing the payload name to `other` while continuing
to call `step` with `offset` makes a valid call. Moving the invalid call to
a guard and selecting the match reached a runtime type exception in
both JS routes. Conversely a matched number from a known numeric parcel
was rejected by all four routes when skipped. Simply forgetting the
outer binding is insufficient. Preserve justified arm-local evidence.

CDC identified the possibility during source review. The initial
arithmetic witness rejected even the unshadowed control, so it does
not prove a finite-number leak. The simpler direct argument isolates
the real issue. `scope.log` initially reused the historical probes
directory. The combined observations are retained under `early`.
After separating those inputs, the restored 39-source family reproduced
the previous comparison byte for byte. The dedicated match matrix
uses fresh directories. Keep `scope` supplemental to the scored rows.

| Matrix of 18 sources × four routes | Valid runs of 40 | Intended errors of 32 | Misses |
| --- | ---: | ---: | ---: |
| 48c6660e | 40 | 14 | 18 |
| First freeze | 34 | 24 | 14 |

Ten misses were on the JS routes for a skipped call, guard, alias
or shadowed callee. Four were the skipped numeric payload. Both positive
and negative controls are required. Extract the first freeze and run
the following to reproduce the 14 named misses and exit 1.

```sh
deno run --no-config --allow-read=final score-match.js final/export/target/p21-lead/match/observations.json final/export/target/p21-lead/payload/observations.json
```

## Historical comparison

The old comparator still reports four changed rows for the one
`edges/inputs/quoted.lykn` program. All include the native check.
Native used to reject the call inside the quoted initializer at 2:25.
It now compiles, matching the JS routes. Both JS outputs and their runs
are unchanged. All four emitted programs fail at runtime with the same
missing `quote` helper (D-2612-QVAL). These are compile-admission
observations only. The reconciliation verifies all four differences
explicitly, including the former diagnostic, emitted code and runtime
failure. An early Lykn scorer chained two method names as a property
and failed. The retained revision calls trim before splitting the result.
The first extraction check needed `counts.lykn` compiled before use.
After that step the original counts, comparison and scores reproduced.

## Guard repair preview

The [later preview](s02e-guard-preview.tar.gz) passed the new 72 match
and 32 wrapper observations. It preceded final test corrections and
Rust formatting. An initial Book check used the skill's `lykn` tag and
found zero examples. The corrected invocation with the Book's `lisp`
tag passed all 545 from the compiler project. Both logs are retained.
Only the subsequent frozen source can support final acceptance.

## Inline subject hold

The [next freeze](s02e-inline-hold.tar.gz) passed 528 observations
with the same two retained limits, the historical reconciliation and
545 Book tests. Full validation stopped at rustfmt on one new assertion.
CDC also questioned the treatment of a directly constructed subject.
Replacing `packet` with `(Parcel:Wrap 40)` preserved the type but lost
the skipped arm's evidence on all four routes. Release accepted both
versions. See `inline-hold/inline.log`. The smaller `inline-pairs` family
omits the named parcel and pairs the number with a string. Its scorer
flags the same four false rejections and two JS errors for missing
proof where a specific type mismatch is expected. The native missing
proof message met the broad diagnostic check. Release missed the four
invalid skipped calls. The [inline preview](s02e-inline-preview.tar.gz)
restored all eight valid numeric observations and rejected all eight
invalid calls. The later native revision additionally restores function
slots, trusted formals and runtime assertion records after speculative
inference. The preview predates those changes.

## Packet SHA-256

| Packet | Digest |
| --- | --- |
| Preview | `f1c895090e5ea005da816e66444d44f5a0402d22b49d241c2e4cbb44032d5d33` |
| Narrowing | `0b9e65e6ec1cf21bcf4323e40a71faf7803e4b2408cacd143b1d2305ec0708f5` |
| First freeze | `1037e6c1bfebf0059c7534f2dfd019223a4b837356c4bd1006e7e7fe9d3341c0` |
| Guard repair preview | `a671cf9f1d5862e6e04432aabae05c26804dc7e2cf56b3f284f91803c1504f0f` |
| Inline subject hold | `1304eb0e51c6fd668072f2f764384f41daa2b0414d2aaf3ac0bb117ba57e9f83` |
| Inline repair preview | `34ee416bcccb0bce7912b99a96ea0b36366340eb58a884da03e5706843415e21` |
