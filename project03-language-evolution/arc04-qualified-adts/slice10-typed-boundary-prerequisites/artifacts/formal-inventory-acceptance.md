# Representative formal inventory acceptance

Sol 6.1 High CDC accepts the corrected D13 evidence at local source
`70db112d703b360a7735f8223c42ad25c674974b` on
`codex/adt-typed-boundaries-11` in `.worktrees/contract-predicate-lowering`.
This accepts a representative inventory, not complete topology coverage,
generator design or TB-02 closure.

CDC separately compiled the final OO fixture through native checked, native
stripped and actual public Source and ran all three with real Deno 2.9.6.
All six commands exited zero, reproducing 16 observations per route, 48 total.
The source fixture SHA-256 is
`61aa92c3e09c6fbd848d1027d34c8b82769a3493ffecbae46e54959022c6127a`.
CLI SHA-256 is `a2b16b1a0086f30dd3c9bc19c550fcb09d7011f85187941242feae20b7930c3f`.
Native unused-binding warnings remain recorded. Root independently replayed
the same final matrix. Raw route output stays in ignored target evidence.

| Measured position | Result and evidence boundary |
| --- | --- |
| Object to typed object alias | All eight callable kinds measured. Ordinary and async func/fn check the selected parent. Native generators omit that parent check. Public generators check the outer same-spelled name and reject valid input. Both are wrong runtime behavior, not invalid JavaScript. |
| Object to typed array alias | Root measured ordinary func/fn passing with real getter, iterator advancement and close before the parent guard. Other callable kinds remain unmeasured. |
| Bare positional nested arrays/objects | CDC measured ordinary named functions and separate genfunc/genfn leaf controls. Valid values pass and wrong leaves fail. These do not assert a parent type. |
| Array to object containing typed object alias | Root measured named func accepting wrong parent natively and checking the outer name publicly, after actual iterator close. Other callable variants remain unmeasured. |
| Direct alias inside array | Root observed native compile success followed by invalid JavaScript, while public compilation rejects. This existing non-support boundary is preserved. |

Eligibility is callable-wide, so isolated passes do not prove every mixed-formal
composition. This inventory does not certify all four-by-eight combinations,
deeper nesting or multi-clause changes. Existing default/rest and seeded-var
collision holds remain intact.

The initial wrong-leaf oracle could not isolate a parent check and was corrected
with a valid defaulted leaf. The async observer now binds the awaited record
before member access. Its original grouping discrepancy is separately tracked
as [D-2612-AWGR](../../../../backlog/discoveries.md#d-2612-awgr--native-emission-applies-member-access-before-await).
The initial unnecessary Deno permission grant is historical only. Corrected
public compilation used input-read/output-write grants and runtimes used none.

The [exact Lykn inputs](formal-inventory/) preserve the corrected matrix,
independent positional controls, root getter/iterator/live-binding controls,
the async delegation counterexample and actual public compiler helper. They
run from the pinned source context with its real project import map. Generated
JavaScript, logs and caches remain under source `target/s10-formal-inventory/`,
CDC `/private/tmp/lykn-s10-cdc/target/` and root target evidence.

Next is an independent candidate comparison against these measured contracts.
No emitter change follows from this receipt alone.
