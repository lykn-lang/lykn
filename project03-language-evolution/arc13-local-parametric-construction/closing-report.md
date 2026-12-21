# Arc13 · local parametric construction

**Verified privately on 2026-12-21.** The compiler is at
`c11e41bf` and the paired Book is at `60da4c0`. The
[gate receipt](artifacts/gates.md) covers both compiler implementations,
workspace and staged packages, the actual browser bundle, and the
rendered Book. The [independent matrix](cdc-verification.md) passed
204 observations and 92 executions. See the [retrospective](cdc-retrospective.md)
for the review findings and repairs.

Qualified constructors now infer arguments from checked payloads. A complete
typed `bind`, an eligible direct local parameter, or a single-expression
return annotation can supply absent arguments. Nested and regular recursive
fields use the selected arguments. Branches contribute their evidence only
when they can finish normally. Type arguments disappear from emitted code,
and `Option:None` retains one runtime object per owner across different
static instances.

The [first checkpoint](artifacts/first-browser-checkpoint.md) measured
93,629 gzip bytes. The final artifact measured 95,848, leaving 2,456 bytes
under the temporary 96 KiB cap. The unchanged measurement recipe and the
[packaged-size backlog](../artifacts/browser-packaged-size-backlog.md) remain
the basis for later size work.

Project11 Arc04 receives evidence for PA-02 and PA-05. Applied
pattern substitution, inference from call results, generic callable binders,
imported evidence, exports, and the frozen producer transition retain their
own scopes. See the [joint L1/L2 promotion receipt](artifacts/promotion-receipt.md)
for the shipped compiler and published Book.
