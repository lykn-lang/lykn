# Independent verification · rebuild

Review the [rebuild packet](artifacts/rebuild.tar.gz) at compiler
`438fdc2a` and Book `d805d824`. Luna 6 High ran the producer and
filesystem checks. Sol 6.1 High reviewed the final evidence and reran
the consumer against a separate empty directory. The first additional
review assignment yielded no receipts. The independent compiler
reviewer performed the completed library review.

- IR-01. See library-final/evidence.md and the retained run receipt.
  ir-review/consumer01.log, schema01.log and fs-example01.log capture
  the separate invocations. The coordinator also recompiled the
  consumers from separate copies, compared both JS files byte for byte
  and ran them again against fresh data. See lead/fs-final.log.
- IR-02. The guide's replacement and shared-object example, the Book's
  two nested frozen ADTs and the receipt chains test different cases.
  The rendered text is present in both formats. Read lead/readings01.log,
  lessonFinal.log and rendered-final.log alongside the editable source.
- IR-03. The full gates belong to the coordinator. The independent
  reviewer examined the fixed-pin receipts and independently replayed
  the five dist entries. The first invocation omitted the required
  root argument. With the distribution URL supplied both compiler
  variants printed 2. The invalid-mode compilation was rejected.
  Read ir-review/report.md for the limits of direct replay versus
  inspection. The package
  pipeline tests stage local assets. They have no registry side effects.

The host here is macOS ARM64. Browser compiler observations use its
JavaScript entry under Deno. This private build does not establish
cross-platform CI or deployment success.
