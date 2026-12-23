# Independent acceptance · private producers

**Pass at `86eccc36`.** Extract the [review archive](artifacts/independent.tar.gz)
at cdc/pv03 alongside the coordinator packet. SHA-256
`79a6e76b4663ddcf2c88212fe9fa049fcbbe5c9b313288dbcd55835a12d97f37`.
Use REPRODUCTION.md, verdict.md and summary.json in that archive.
A fresh extraction reproduced the summary byte for byte and passed
deno check on strict-closure.ts. The final packet includes the native
test attachment diff. An earlier coordinator packaging attempt looked
for that diff before it was ready. The reviewed archive supersedes it.

Sol 6.1 High independently replayed the native and Public changes
prepared by separate Luna 6 High contributors. The coordinator ran
the full [integration gates](integration.md), the [browser tests](browser-check.md)
and the 18-graph comparison. The independent reviewer did not claim
an in-app browser run. The tests used a separate compiler copy with
a test-only Rust attachment. No live compiler edit was required for
review.

The reviewer accepted the [direct producer](direct-builds.md) after
[correction 01](correction01.md) and the [generic producer](generic-builds.md)
at its second checkpoint. The coordinator then observed a mismatch on
normalized exports and preserved the first Public closure source before
[correction 02](correction02.md). Independent final replay used the
corrected implementation. All 21 final source pins matched before
and after the replay, manifest SHA-256
`8517d49f30b62670377e7a1bed181bc37f3fe7afd82af3ca58bda83f30650d80`.

| Independent observation | Outcome |
| --- | --- |
| Native direct, generic and closure review | 5 + 4 + 3 tests passed |
| Public closure observations | 54 passed, including expected errors |
| Earlier Public generic checks | 35 passed |
| Actual ESM closure cases | Five per compiler, an extra native stripped case and both shared programs on each |
| Direct and generic runtime replay | 13 native and seven Public cases passed |
| TypeScript | Strict closure consumer and four earlier consumers passed. Unmasking the closure negatives gave seven intended errors |

The original owner and spelling survive intermediate aliases. A
grounded cycle, an unused dependency, a different installation and
an ungrounded cycle have distinct checks. Changing source, resolution,
compiler, assertion mode or product invalidates old evidence. Public
input accessors were rejected with no getter effects. The scope is the
[private adapter](closure-contract.md) and excludes public activation,
imported consumer lowering and helper proofs.
