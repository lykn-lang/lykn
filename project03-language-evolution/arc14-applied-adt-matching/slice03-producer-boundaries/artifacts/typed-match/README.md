# Applied results from a match · iteration 10

**Accepted locally at `5b895dcd23c02cd6c585ded44525483c4b51ed63`.**
The commit matches the [reviewed patch](REVIEW.md) byte for byte.
The [independent packet](independent.tar.gz) met all 360 expectations
on 36 sources. It includes 195 static rejections and 165 admissions.
The latter include 108 normal executions, 24 expected throws and 33
check-only results. Independent Rust match checks passed 121/121
with local execution available after two sandbox errors. Public and
browser focused tests passed 20/20.

The [combined check](make-check.log.gz) passed with
`RUST_TEST_THREADS=1 make check`, including 1,425 Rust library tests,
workspace tests, 1,884 Deno tests and 495 documentation tests.
[Committed citations](cited.log) passed for 66 documents.

The result annotation supplies both slots even though a single
constructor uses only one. Each arm that can produce a value must
establish the same complete instance. This [runnable example](../composition/matrix/fixtures/result-join.lykn)
exercises both outcomes and prints `7 missing`.

```lykn
(type Choice Good Bad)
(type (Result T E) (Ok :T value) (Err :E error))
(bind first Choice:Good)
(bind (:Result :number :string) answer
  (match first
    (Choice:Good (Result:Ok 7))
    (Choice:Bad (Result:Err "missing"))))
```

Changing the error to `9` in the [negative control](../composition/matrix/fixtures/result-conflict.lykn)
produces a number versus string diagnostic at 7:29 on native.
Public and browser identify `Result:Err` and both types. A throwing
arm contributes no instance. A prefix expression can invalidate an
alias even when only the final expression supplies a value.

The contract covers checked, local values. A proved monomorphic
subject can select independently established results. Its identity
alone does not prove a field's applied type. Applied subjects retain
field substitution, including [the zero-field alternative](../composition/retention/applied-match-result.lykn).
The unannotated and arbitrary call-result limits remain. No generic
package, imported evidence, runtime tags, new syntax or propagation
operator was added.

## Evidence at the combined candidate

The compiler task branch is `codex/p03-a14-s03-producer-boundaries`
in `lang/.worktrees/p03-a14-s03`, base `643f8b68`. Two Luna 6 High
CC contexts owned Rust and Public/browser separately. Sol 6.1 High
CDC used a detached checkout. [Coordinator receipts](verification.tar.gz)
contain the exact patch, raw streams, configuration and summaries.

| Gate | Observation |
| --- | --- |
| [Prospective checks](../composition/matrix/accept.lykn) | 36/36 in each stage. The prior candidate failed 24. |
| [Composition](verify-matrix.lykn) | 276/276 per stage, sharing one 46-row classic run. All 60 successful generated Public/browser files matched across build and dist. |
| [Nested and recursive retention](verify-retention.lykn) | 280/280 build, 280/280 dist and 56/56 classic. The historical 31-source archive remains unavailable. |
| [Additional nested results](nested/cases.lykn) | 72/72 across six routes and two profiles. Direct and prebuilt results return 7. Writes through a child alias prevent a typed call. The dynamic read sees `changed`. |
| [S01 reconciliation](reconcile.lykn) | 375 previous outcomes retained, including 28 known diagnostic variants. Exactly five earlier rejections now pass for `cdc-applied-match-result`, printing `Some` on all four execution routes. |
| [Aliases](../ordinary-alias/controls/README.md) and [reconstruction](../restart-reconstruction/README.md) | 160/160 and 108/108 respectively. |
| [Erasure and consumers](../composition/abi/README.md) | 11 compile and nine audit checks, eight runtime assertions and stripped identity. Both generic profiles ran. Valid consumer passed. Write and unrelated-owner controls failed with TS2540 and TS2322. |
| [Book](../composition/book/README.md) at `c4db3d1` | 48 runtime observations reproduced byte for byte, 24 enabled fences passed. The earlier rendering and link checks stand. |
| [Pinned size](size.log) | 104,049 gzip bytes on Deno 2.7.7, up 668 from iteration 09, with 6,543 bytes left under 108 KiB. Existing astring warning retained. |

### Replay

Use Deno 2.9.6 for execution and a clean build and staged dist.
Use the [iteration 08 matrix procedure](../composition/matrix/README.md)
with `verify-matrix.lykn` as `verify.lykn`. Preserve the original
`accept.lykn`. Use the [retention procedure](../composition/retention/README.md)
with `verify-retention.lykn` as `compare.lykn` on the new compiler.
The historical expectations remain alongside their original receipts.
The only retention change is the applied-result positive. The matrix
adds that positive for direct and prebuilt values and checks the
conflicting payload at its use. Old baseline failures remain in the
[attempts archive](attempts.tar.gz).

For the six additional sources, use the same matrix layout in a
separate scratch directory. Place [the generator](nested/cases.lykn),
[driver](nested/replay.lykn) and [verifier](nested/verify.lykn) at
its root. Keep `classic.lykn` and `fixtures/compile-public.lykn`
from the original matrix. Compile the generator and run it first with
`deno run --no-config --allow-write=fixtures,cases.json target/cases.mjs`.
Run the staged driver before the classic driver to generate the manifest.
Run the verifier with read access to `target`. For historical S01
comparison, extract the coordinator receipts and run the compiled
reconciler from `prior` with read access to
`target/replay-s01/observations.json`.

### Corrections and limits

- Both backends had tests requiring the old result restriction.
  The replacement tests retain unannotated rejection and add valid
  uses, conflicting arguments, stale aliases and shadowing. A preview
  lost an earlier typed bind check in Public, and another treated a
  pattern as a call. Both are covered in the final replay.
- The reviewer caught native `return throw` and an unreachable
  constructor being used as a result after a throw inside Public
  `do`. Native now lowers the value-producing match arms through the
  existing destination-aware emitter. Public checks for abrupt
  prefixes before joining results. The extra native subprocess test
  drafted during the freeze is archived separately and excluded from
  the reviewed diff. The retained unit test checks emission. The
  independent packet executes selected and unselected paths.
- The first nested helper included an unused callable in a dynamic
  control. Moving it after the result introduced a separate native
  declaration-order limitation. The retained comparison declares the
  same typed consumer before the values in all cases that use it.
  The late-declaration control with a direct constructor instead of
  a match fails identically on `643f8b68` and this candidate.
  Earlier sources and results remain under `nested/initial` and
  `nested/late-declaration` in the attempts archive. The initial
  matrix verifier draft put two expressions in a `cond` clause and
  failed to compile. Its log was overwritten during correction.
  The corrected helper failed the old compiler on 36/276 rows and
  the retention verifier failed it on 10/280.
- Guide 05 and Book §10.8 cover applications and consuming a matched
  value. A teaching follow-up can now show how the surrounding type
  supplies the two slots to different arms. Review §10.7 and Guide 00
  alongside it. No Book or guide changes in this compiler pass.
  Keep historical corpus reconciliation and slice acceptance separate.
