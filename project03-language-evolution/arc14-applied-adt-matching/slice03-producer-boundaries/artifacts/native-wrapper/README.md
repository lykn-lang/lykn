# S03 iteration 06 · native frozen wrapper

Sol 6.1 High CDC [accepted](independent/verification.md) Luna 6 High CC's
repair on `codex/p03-a14-s03-producer-boundaries` at
`ade5f1bc4934341a5908d7377d5fb80723dd462e`. The base is `725bccc4`.
The native checker and four regression tests share the single changed
file `crates/lykn-lang/src/analysis/parametric_construction.rs`.
The [ordinary late-alias case](ordinary-late-alias.md) stays open.

## Why the example failed

In the [original example](../witnesses/native-frozen-opaque-child.lykn),
`Crate<number>` contains an `Option<number>`. Freezing the crate fixes
which option it holds. A callback can still change the option's payload.
The checker had inferred stability from `number` alone and restored
earlier bindings on guard fallthrough. It now inspects the declared
fields after substitution, tracks mutable references through aliases
and carries only surviving evidence into later arms. A primitive copied
before the guard still has its original value. A frozen case's own
scalar also remains usable, including in the [mixed case](controls/mixed.lykn).

The original check and both emission modes now reject at the argument
to `read-number` under both profiles. A later argument that may mutate
the earlier wrapper also invalidates the earlier proof. No syntax,
runtime representation, public compiler or Book changes.

## Verification receipts

| Check | Result |
| --- | --- |
| [Independent before](independent/before-summary.json) and [after](independent/after-summary.json) | 24 stale admissions removed. All 112 final expectations matched, including 28 native checks, 56 native emissions and 28 Public compiles. 33 emitted programs ran. |
| [Supplementary observations](independent/edges-observations.json) | Six alias and guard probes × two profiles × three modes × two revisions. Read the review for the 72 observations and the ordinary exception. |
| [Coordinator checks](controls/README.md) | 30 observations per revision across five routes. The repaired verifier rejects exactly three baseline rows. |
| [Focused tests](independent/candidate-parametric-tests.log.gz) and [full make check](make-check.log.gz) | 37 focused, 1,418 Rust library, 1,877 Deno and 495 compiler documentation tests passed. Post-commit cited paths passed on 66 documents. |
| [Retained boundary log](controls/boundary.log) | 117 unchanged. Three frozen native outcomes now reject a stale primitive use. |
| [S01](controls/s01.json.gz) and [reconstruction](../restart-reconstruction/verification-final-corrected-oracles.log) | 380 S01 observations match the transfer record after checkout-path substitution. All 108 reconstruction checks matched the existing log byte for byte. |
| Paired Book `c4db3d1` | [24 enabled fences](controls/fences.log) passed with four explicit skips. All 48 runtime observations matched the [prior matrix](../typeof/cdc/book/book-candidate-final-observations.json) byte for byte. |
| [Browser size](browser-size.log) | Pinned Deno 2.7.7, 102,627 gzip bytes under the 108 KiB cap. Classic bundle SHA-256 matches [iteration 05](../typeof/README.md). Existing astring condition warning retained. |

The isolated full gate used Deno 2.9.6 and a separate native cache.
Release-mode CLI SHA-256 was
`64cc872c43259e4dd85d864e1a45b8d729f341e5e586a679c4da6d57580f2762`.
Build and dist succeeded. The staged JS checker matched the source.
The CC sandbox run initially had 35 process-permission failures and
1,382 passes. The rerun with working process permissions passed all
1,418 library tests. The full gate repeated them after the last
pure-guard assertion. [Intermediate attempts](controls/README.md)
are retained separately.

## Reproduction

Compare `git diff 725bccc4 ade5f1bc | shasum -a 256` with the
[reviewed digest](independent/verification.md#candidate-review).
Copy the independent folder to `target/wrapper-review` in a fresh
compiler checkout. Preserve its two seed inputs and let the driver
write the remaining fixtures. Run the review commands at the baseline,
copy the debug CLI to `target/wrapper-review/before-lykn`, then repeat
at the candidate with `after` as the phase. Use a scratch copy for
generated observations. The coordinator's stronger return example
referenced in the review is archived [here](controls/late-alias-return.lykn).
For the paired Book and reconstruction use the [Book commands](../book-restart.md),
[portable runtime driver](../typeof/cdc/README.md) and
[reconstruction commands](../restart-reconstruction/README.md).

S03 still needs the ordinary finding resolved, the missing S02 replay
inputs and the remaining composition checks. No release integration
or publication is implied.
