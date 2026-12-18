# Independent CDC verification

Sol 6.1 High accepted all three LA criteria on
`4be6c3ee307d674281461b81df7915fa13f943fc`, tree
`2b77f19db57c257bc28083f3da7e913e6ebc7204`.
The published base is `be18fd3427eb476ef2dc6e8fcb2fd93e3353c8cc`.
Both the preparatory release runtime lease and the final task
build/runtime lease were returned, with clean tracked status and
exact pins retained. The review and preparation records are
included in the [closing report's](closing-report.md) replay packet.

| Row | Disposition and discriminating evidence |
| --- | --- |
| LA-01 | Reproduced original and nested statement awaits, checked result/post paths, lexical scope, loop skip and break, original early-return target and established explicit-return behavior. |
| LA-02 | Reproduced awaited initializer/body/default, returned Promise identity, selected error identity, skipped branch and deferred callback timing, single-carrier reference and constructor/field/array values. Typed scoped-let tails and seven actual raw-tail diagnostic routes pass. |
| LA-03 | Reproduced canonical, embedded parity, 49-Source replay, two independent empty-cache transports, prior S27/S14 and async value controls, and bundle gate. |

The 49 Sources were exercised independently across actual
native checked/stripped, public, browser, native kernel JSON
through the public writer checked/stripped and freshly
materialized standalone embedded routes. All 343 module
evaluations matched frozen values and actual exit and stderr
expectations. Seven raw-tail negative controls pass the
diagnostic expectation. A scoped let consuming an awaited
binding has the same observed tick result `[[1,1],2]` as
the separately executed single-carrier reference.

Independent canonical `make check` passed 2,228 Rust tests
across 65 groups, 1,779 Deno tests with 117 steps, and 491
documentation tests (15 skipped blocks in the log). Six
embedded populations and 20 canonical/materialized byte
comparisons passed. Initially empty, distinct Deno caches
proved the existing 108 cold formal-transport evaluations
and strict negative plus 26 new scoped-let KJSON executions.
DD-37 measured 78,270 gzip bytes within 81,920.

The final candidate had no semantic replay failure.
Evidence-helper delimiter and read-scope corrections are
retained in the packet. The earlier prospective expectation
of an explicit-return post event was revised against the
actual released direct-return comparator outside scoped let.
The original expectation remains in the record.
