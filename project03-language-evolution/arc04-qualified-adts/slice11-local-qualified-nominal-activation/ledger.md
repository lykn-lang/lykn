# Local qualified ADT activation ledger

All delivery rows are open. The [release preflight](artifacts/release-preflight.md)
records baseline observations, not implementation acceptance.

The [checkpoint receipt](artifacts/d01-d02-verification.md) records the
local owner lookup and the Chapter 38 structural examples. The
[independent join](artifacts/d01-d02-final-review.md) accepts them at
compiler `c8a04caa` and corrected Book `b69fa883`. This adds evidence
toward LQ-01 and LQ-05. The full criteria below remain open.

The [D03 direct-call receipt](artifacts/d03-call-verification.md)
adds fixed-argument diagnostics and mode-preservation evidence to
LQ-01. The [construction preflight](artifacts/nominal-construction-preflight.md)
records the failing baseline for LQ-02 and the real host-reference
seams available to the next compiler increment.

The [D04 construction receipt](artifacts/d04-construction-verification.md)
and [independent join](artifacts/d04-joined-independent-review.md)
add real namespace, descriptor and owner-token evidence toward LQ-02
and the paired §10.2 lesson toward LQ-05. The temporary activation
boundary holds until the remaining S11 migration and S12 composition.

The [D05 matching receipt](artifacts/d05-matching-verification.md) and
[independent joined review](artifacts/d05-matching-independent-review.md)
record the verified private local matching checkpoint. This adds
checked and stripped dispatch, native closed-family proof, effect ordering
and Book §§10.3–10.4 evidence to LQ-01, LQ-03 and LQ-05. The full slice
ledger remains open for named guards, migrations and composition.

The [D06 receipt](artifacts/d06-named-guard-verification.md) adds independently
verified LQ-04 evidence at checked boundaries for active local owners, with
exact source selection and stripped controls. The paired §10.2 lesson adds
evidence to LQ-05. The temporary activation bridge, corpus migration, and
S12 export composition keep the final ledger open.

The [joined verification](artifacts/d08-d10-joined-verification.md) and
[independent review](artifacts/d08-d10-independent-review.md) verify
D08 source examples and paired Book lessons, and D10 directly owned
private fixtures. LQ-05 keeps the real DD-37 size condition open
(84,362 gzip bytes versus 81,920). The [activation disposition](artifacts/d09-activation-disposition.md)
keeps LQ-06 open for exact export provenance, strict-kernel behavior
and S12 composition.

The [D11 export receipt](artifacts/d11-export-provenance-verification.md)
adds exact expanded binding and real JS/TypeScript consumer evidence
toward LQ-06. The [v1 proposal](artifacts/legacy-to-v1-transition-proposal.md)
awaits approval. The [D12 experiment receipt](artifacts/d12-browser-size-experiments.md)
keeps LQ-05 open at the D11 control (84,789 gzip bytes against
81,920). B1 adds 72 gzip bytes. B2 adds 67 gzip bytes and changes
behavior when source binds `get`.

| ID | Criterion | Reproduction required | Origin | Status |
| --- | --- | --- | --- | --- |
| LQ-01 | Local ownership, aliasing, constructor/pattern arity and name diagnostics agree in native and public Source. | Positive same-unit, inline-export declaration and lowercase immutable alias cases. Negative unknown qualified case, direct zero call, short/long call or pattern, mixed root owner, unsupported nested declaration and duplicate/reserved/normalized name. Preserve computed and ordinary methods and repeat/fail/recover in one compiler process. Run checked, stripped and native check as applicable. | LC-02, LC-03/04, S08/S09 | open |
| LQ-02 | Qualified construction supplies nominal values and obeys static and runtime order. | Separate same-spelled cases in two owners, two actual evaluations of one private source, detached fielded call, singleton identity, descriptors and mutability, reserved tag, safe payload key, protected-root shadowing and inherited descriptor pollution. Exact alias TDZ suppresses argument effects. | LC-03, LC-01 | open |
| LQ-03 | Recursive qualified matching uses the correct owner per field and preserves observable effects. | Closed and open subjects, wrong owner/plain tag/null/primitive, false guard with later successful arm, root and nested qualifier timing, once-per-reached-occurrence getter order (across two clauses), thrown identity, mixed roots, arity and retained reachability/exhaustiveness. Checked and stripped dispatch must agree. | LC-04, S10, Project11 | open |
| LQ-04 | Checked named guards validate the selected value, owner and case plus the existing declared field checks. | Local named constructor fields, binds, function formals and returns at admitted sites. Check valid, wrong-owner, plain structural, wrong case and bad-payload outcomes. Compare checked and stripped against S10 controls, including required selected-value effects. | LC-04, S10 | open |
| LQ-05 | Migrations and the paired Book deliver a runnable local feature across actual compiler routes. | Classify actual corpus/example occurrences before migration. Preserve structural and ordinary code. Record exact source/Book pins, canonical build, lint and tests, cold and actual writer checks, browser budget, executable Book fences/output/negatives and configured HTML and EPUB, plus independent reading. | LC-07 subset, Project11 Book | open |
| LQ-06 | Scope and handoff preserve prior and downstream contracts. | Independent row walk joins evidence to exact commits, notes scope limits and record owners, and confirms S12/S13/Arc06 and open QA/LC criteria. Resolve any same-unit/public export integration dependency before activation. | LC-05–08, Arc04/Arc06 | open |
