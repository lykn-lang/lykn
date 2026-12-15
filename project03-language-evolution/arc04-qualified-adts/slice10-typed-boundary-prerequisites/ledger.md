# Typed guard and boundary prerequisites ledger

Opened 2026-12-14 from published release `7a5db687`.
[Plan](slice-plan.md) · [Initial CC prompt](cc-prompt.md)

| ID | Criterion | Verification | Status |
| --- | --- | --- | --- |
| TB-01 | The existing `:symbol`, `:bigint` and `:promise` builtin guards agree in native and public Source. | [Independent predicate verification](cdc-verification.md#initial-assignment--builtin-runtime-predicates) reproduces actual checked guards, accepted and rejected values, host hygiene and native stripping at `683a1cc4`. The separate overload-selection baseline remains recorded. | done |
| TB-02 | An admitted nested annotation tests the selected value and preserves observable order. | [Delivery 01](cdc-verification.md#delivery-01--selected-clause-body-object-projection) is [published](artifacts/release-s10-promotion.md) at `62120687`. [Delivery 02](artifacts/formal-parameter-proof.md) proves scope and generator staging. [Delivery 03](artifacts/nested-default-binding-prerequisite.md) published the native prerequisite at `e4d431b7`. [Delivery 04](artifacts/ordinary-callable-delivery.md) independently accepts ordinary object-path projection at `d0249127`. [Delivery 05](artifacts/async-callable-delivery.md) independently accepts async object-path projection for callables without own body hoists at `5edc13c3`. Async hoists, generators and iterator-crossing setup remain open. | open |
| TB-03 | Existing `:void` positions and checked versus stripped behavior have explicit, tested dispositions. | Actual return/no-value cases and supported positions, expected rejection and diagnostic ownership, stripped effect and admission checks on native CLI, and the existing checked public routes. | open |
| TB-04 | Native, public, browser and embedded boundary behavior composes and the user guidance matches it. | Canonical suite, focused native/public runtime, matched embedded mirrors, cold copied CLI, exact supported API/guide audit, runnable Book examples and pinned independent review. | open |
| TB-05 | S10 hands off the verified boundary prerequisites to S11 without reducing wider obligations. | Exact composition, five-row close, retrospective, original LC-04/05 trace, S11–S13 and Arc06 handoffs. | open |
