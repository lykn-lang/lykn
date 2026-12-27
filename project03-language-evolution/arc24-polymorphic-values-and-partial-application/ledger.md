# Arc24 acceptance

[Plan](arc-plan.md) · [Project](../ledger.md)

| ID | Composed requirement and verification | Origin | State |
| --- | --- | --- | --- |
| PV-01 | Trace every surviving parameter to its declaration. Test a fixed parameter, a shared constraint, a mutable escape and a value with no declared scheme. | Reviews 5, 7, 8 | Queued |
| PV-02 | One evaluated singleton remains identical through two aliases used at number and string in either order. Reject singleton calls and contradicting explicit specialisation. | Review 8 | Queued |
| PV-03 | Resolve the partial surface and evaluation contract against explicit closures. Record the boundaries and user-visible decisions before implementation. | Review 7 | Queued |
| PV-04 | Ordinary partials match the agreed closure in value, order, invocation count, failure timing and rejection of unsupported shapes. | PV-03 | Queued |
| PV-05 | Generic constructors and functions retain precisely the residual scheme. Exercise independent reasons and conflicting shared parameters. | LD-05, PV-01 | Queued |
| PV-06 | Native, stripped, Public, browser and supported module consumers agree on static errors and runtime behaviour. Compare emitted and unused bytes, declarations and browser cap. | LC-04 | Queued |
| PV-07 | Reproduce both retry readers against direct matches, verify failure identity, delivery, examples, guide and Book, and return explicit remaining limits to the consumers. | GC-04, RP-03 | Queued |
