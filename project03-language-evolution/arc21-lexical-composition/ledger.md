# Lexical composition acceptance

[LC-03 landed](release-87359a59.md) at 87359a59 with GC-03.
[LC-04](slice04-acceptance-and-teaching/ledger.md) is active.

[Plan](arc-plan.md)

LC-02 can use [required constructor lists](../arc22-required-constructors/closing-report.md)
on local d0ef1e3d after the [Arc22 handoff](../arc22-required-constructors/slice04-teaching-and-acceptance/artifacts/composition-handoff.md).
[LC-02](slice02-local-owner-selection/closing-report.md) verified
local selection at 9bfb6d09.
The LC-01 revision [landed on release/0.6.x](release-ac262de0.md)
with six green hosted jobs.

| ID | Requirement | Evidence |
| --- | --- | --- |
| LC-01 | Stable stage forwarding in native, stripped, Public and browser with accurate rejection and mutation controls | [S01](slice01-stable-callback-forwarding/closing-report.md) verified on ac262de0 |
| LC-02 | Checked owner selection for three families in one lexical scope. Fix non-payload slots. No registry or fallback to shifts on failed calls. Reject missing, duplicate and conflicting evidence. | [Verified locally](slice02-local-owner-selection/closing-report.md) at 9bfb6d09 |
| LC-03 | Imports, aliases, lexical shadowing, unselected JS operators, declarations, erased evidence, diagnostics and fresh module consumers on both compilers | [Verified locally](slice03-imported-owner-selection/closing-report.md) at 87359a59 |
| LC-04 | Cost, release checks, project handback and human review | [Technical subset](slice04-acceptance-and-teaching/closing-report.md) and [source review](../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/source-review.md) complete. Compiler follow-up open. |
