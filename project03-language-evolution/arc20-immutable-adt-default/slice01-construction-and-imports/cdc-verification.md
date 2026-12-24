# Independent verification · compiler

Luna 6 High contributed the implementation. Sol 6.1 High independently
constructed runtime, diagnostic and module controls. Use the
[compiler packet](artifacts/compiler.tar.gz) for the actual source,
logs and CDC report. The [build evidence](../slice02-rebuild-and-teaching/artifacts/rebuild.tar.gz)
contains the combined checks. See the [correction](cc-prompt-iteration01.md).

The original 28-row diagnostic trial on e9299b62 found twelve missing
native rejections across four receiver forms. Native code really emitted
a deletion or a write to the value slot. The same cases were rejected by
Public. The corrected `438fdc2a` passed all 46 rows on each of native,
Public source, staged Public and staged browser. Each run rejects 42
writes and allows four controls. The verdict check is
cdc/final-diagnostics-summary01.log. Static detection is bounded by
the receiver facts available at the write site.

The independent runtime harness passed ten groups on each of the
three JS routes plus checked and stripped native. The groups cover
descriptor and actual mutation, reference sharing, hidden identities,
expanded and generic owners, direct writes, lexical shadows and nested
cells. Retain the initial native shadow failure. The baseline compiler
emits the same object-returning arrow with no return value, recorded
under [D-2612-AROB](../../../backlog/discoveries.md). The final control
uses a callback with an unambiguous return and still requires the
shadowed value to accept a write.

The coordinator also exercised the final dist entries and native
checked and stripped output with lead/shape.lykn. Each route protected
four fielded and singleton shapes, including a rejected prototype
replacement, unchanged prototype, non-extensibility, rejected tag
redefinition and failed deletion. See lead/shape01.log.

The managed graph separately tests omitted profiles, owner and case
identity through forwarding, readonly declarations on native, nested
sharing, and rejection of stale or substituted products. Explicit
profile controls check the current producer contract.
