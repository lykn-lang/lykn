---
project: project03-language-evolution
arc: arc04-qualified-adts
slice: slice09-public-resolved-owner-case-unit
status: closed
version: "1.5"
depends-on: [slice08-native-resolved-owner-case-unit]
---

# Public resolved owner and case unit

2026-12-14. [Final independent verification](cdc-verification.md#delivery-03-final-source-and-slice-verification)
accepts the source at `b6903e12`. The [closing report](closing-report.md)
walks the five rows and routes the remaining feature to S10–S13 and Arc06.

2026-12-14. The operator opens S09 after the independent native S08
[release promotion](../slice08-native-resolved-owner-case-unit/artifacts/release-native-owner-case-promotion.md).
The source checkout is `.worktrees/contract-predicate-lowering`, branch
`codex/adt-public-owner-unit`, from published `release/0.6.x`
`1435a8065dedfec3105a372af7f638969e54e775`, tree
`39d01e681f55a92e5d1c1355cf5634c83b42f79d`. Autonomous Mode uses
Luna 6 High CC and separate Sol 6.1 High CDC. Sync from GitHub before
source commits and keep release integration linear and separately authorized.

Delivery 01 rebased during implementation onto published `7fb021a3`
after the local release fast-forward. The first delivery moved from
`592465fc` to patch-equivalent `c63a9aed`. The new scoped `let` forms
bring their initializer and body scope, earlier-pair visibility, and
restoration into PO-02's source occurrence proof.

## Outcome

Public Source expands with one fresh, owned semantic context per whole or
fragment invocation. Actual source occurrences can carry private owner and
case requests. Local declaration identity and lexical scope survive expansion,
and an owning finalizer resolves its requests using that invocation's
facts. The result is ordinary self-contained kernel output. Preserve
current macro order, effect order, legacy flat admission, diagnostics,
and supported public and embedded entry points.

The [S01 contract](../slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md)
and [accepted native preparation](../slice08-native-resolved-owner-case-unit/closing-report.md)
set the identity and pairing boundaries. The [B1 and B2 carry-forward](../slice03-local-qualified-nominal-core/ledger.md)
supplies the per-call context and lexical foundations.

## Implementation sequence

1. Replace the legacy field-only entries with unit-owned local declaration
   and case facts in the existing expansion context. Use the actual
   declaration emitter and current flat pattern field consumer. The
   [initial assignment](cc-prompt.md) covers this step. Keep prelude
   metadata and unregistered structural fallback at their established
   boundaries.
2. Capture exact lexical owner and case requests at the actual source
   occurrence. Preserve shadowing, forward type references, ordinary
   value uses, grouped binding order, and independent lexical frames.
   Use the scope and form-role projections already used by public Source.
3. Close the request set at its owning whole or fragment finalizer before
   later compiler-private name and host processing. Verify ordering,
   purity of observation, recovery after failure, ownership, and the
   actual public, browser compiler, and cold embedded routes.

S10 owns typed guard and boundary behavior. S11 owns qualified
constructor and pattern admission and coherent nominal activation.
S12 owns local public declaration and consumer ABI. S13 owns trusted
initialization. Arc06 owns imported identity, build/package integration,
the API and documentation audit, and its conditional follow-up. The
original LC-02/05 and QA-03 obligations remain at those wider scopes.

## Opening evidence

`packages/lang/mod.js` composes `read → expand → compile`. Whole expansion
enters `expandWithMacroImports`, which runs Pass 0 imports, Pass 1 macro
registration, and one ordered Pass 2 expansion. `pass2ExpandAll` and
`expandExpr` each create a fresh `createSurfaceTypeContext()` instance.
`classifier.js::emitTypeMacro` currently stores raw flat case names and
field lists. `surface-helpers.js::compilePattern` reads those entries
when lowering registered constructor fields. `expandExpr` has its own
fragment boundary and caller binding-set contract. Raw `compile` and
`compileExpr` consume kernel forms. The browser compiler shares the
expansion core through its host-specific adapter.

The checked-in `test/forms/surface-type-context.test.js` already exercises
prelude fields, structural fallback, re-entry, failure, and fragment
isolation. The `macro_dependencies.rs` cold materialization test covers
the mirrored public package and the actual copied-CLI consumer.

Luna's read-only source census identified the declaration and field
consumers in the existing Pass 2. Sol independently checked the opening
against the published source pin and the actual public, fragment, browser,
and materialized entry points. The first prompt is ready on that basis.

## Assignment history

| Date | Assignment | Purpose | Disposition |
| --- | --- | --- | --- |
| 2026-12-14 | [Initial CC prompt](cc-prompt.md) | Unit-owned public declarations and cases with the existing flat field consumer | Issued |
| 2026-12-14 | [Delivery 01](cc-prompt-iteration01.md) | Source occurrence requests and whole and fragment finalization | Issued from independently accepted `592465fc` |
| 2026-12-14 | [Delivery 02](cc-prompt-iteration02.md) | Correct the alias initializer observation and distinguish lexical names, literals and annotations | Assigned after independent review held `29ef52d9` |
| 2026-12-14 | [Delivery 03](cc-prompt-iteration03.md) | Observe the sole macro result actually forwarded by the scalar initializer consumer | Assigned after independent review held one result-shape case at `8d081a74` |

## Version history

- 2026-12-14 v1.0. Open public owner and case preparation from the
  verified S08 release and issue the first bounded implementation prompt.
- 2026-12-14 v1.1. Record independent acceptance of the declaration and
  case facts at `592465fc`. Issue the source request and finalization
  assignment, including already consumed callable header slots. Keep
  qualified namespace collision enforcement with S11.
- 2026-12-14 v1.2. Record the concurrent release advance to `7fb021a3`
  and composition with its new scoped `let` support. The original prompt
  and its earlier acceptance retain their exact source pins.
- 2026-12-14 v1.3. Preserve the held candidate and consolidate the three
  independent alias initializer findings in delivery 02. The five
  original criteria and the later guard and activation scope carry forward.
- 2026-12-14 v1.4. Preserve the independent 24-case result-shape census.
  Correct the scalar scoped-let observation while retaining the existing
  statement outcomes, rejection behavior and original criteria.
- 2026-12-14 v1.5. Close S09 at independently validated `b6903e12`.
  Preserve all delivery and review records and hand off the accepted
  source facts to the existing downstream owners.
