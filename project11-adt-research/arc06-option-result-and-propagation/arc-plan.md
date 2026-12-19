---
project: project11-adt-research
arc: arc06-option-result-and-propagation
status: planned
version: "0.1"
planned-release: null
related: [project03-language-evolution, project07-core-library-research, project15-named-options-and-filesystem]
---

# Option, Result and structured propagation

Compose the optional Option and Result library surface with the accepted
parametric type system and reliable Result propagation, using actual
filesystem and decoder consumers to establish idiomatic Lykn source.
The existing Arc02 [library proposal](../artifacts/option-result-api-proposal.md)
owns the starting API design and comparison evidence. Its choices remain
proposals to settle at the appropriate gate. The earlier
[DD-17 design](../../project01-mvp/arc03-surface-language/artifacts/design/06-final/0022-dd-17-type-match-algebraic-data-types-and-pattern-matching.md#option-and-result--stdlib-with-compiler-recognition)
records a future Rust-style `(try! expr)` form. The current opt-in core
library direction governs library delivery.

## Candidate slices and dependency order

| Slice | Usable result | Dependencies |
| --- | --- | --- |
| S01 private API and concrete local propagation design | Use actual named local Result families and existing matching/guard support to evaluate pure mapping, sequencing and a failure-preserving read pipeline. Settle the recognition mechanism, propagation target, error identity and unknown/foreign behavior. | Arc02 API proposal, current local qualified ADTs; may proceed beside Arcs03–05 |
| S02 bounded local propagation compiler proof | Deliver reviewed local `try!` semantics in specifically admitted positions. Reproduce the current value-match return/IIFE limitations and prove early return reaches the correct callable while preserving selected values and error identity. Cover checked/stripped, async, contracts and cleanup for admitted cases. | S01 approved propagation contract, applicable Project03 lexical completion/return and ADT contracts |
| S03 canonical optional Option/Result packages | Deliver the agreed reusable families and small functional API with matching nominal owner/module interfaces, checks and actual package/declaration consumers. Use parametric payload relationships for the typed public API. | Arc02 accepted API, Arcs04–05 for typed canonical API; relevant Project03 Arc06 delivery |
| S04 generic and imported propagation | Compose `try!` with real optional Result imports and the accepted error-type compatibility/conversion policy. Verify distinct success types and preserved error type or explicitly selected conversion; cover nested/admitted contexts with effect ordering and correct callable/cleanup behavior. | S02, S03, Arc05 type relationships |
| S05 consumer and authoring composition | Prove optional dependency behavior and an actual file/JSON decoder workflow using Project07 evidence. Compare idiomatic source, full result/error payloads and emitted behavior; paired Book/guide, independent review and operator code-shape feedback. | S03–04 and actual supported Project07 specimen |

A concrete local propagation proof is independent of a general parametric
type implementation; the final shared typed pipeline needs the relevant
Arcs04–05 guarantees. A separately authorized dynamic-payload experiment
must retain its actual limitations and avoid premature stable public ABI
or promises about static typing.

The first `try!` investigation should work with resolved owner/case facts
and an explicit protocol for Result-like values. Consider recognition and
error compatibility against real type evidence, rather than special-casing
case spellings. The expression is evaluated once; the success value flows
to the requested use, while a failure returns from the defined lexical
callable, preserving identity or applying an explicitly specified
conversion. Define how async results, return contracts, cleanup and macro
expansion interact. The early-return operation is a language control-flow
contract, distinct from parametric type inference.

The Project07 discussion on release 746202ca observed that a return inside
an initializer's match can emit invalid native JavaScript or return from
a public IIFE. A direct statement guard with pure value matches succeeded
on both compilers. Treat these as leads to reproduce and constrain at slice
entry; the planned proof is a new independent validation obligation.

The filesystem package remains an available host-error boundary; the
design must settle where expected filesystem/parse/validation failures
are translated into typed Result values while preserving underlying
context. Project07 retains production JSON/YAML library, separate
authoring, document fidelity and human acceptance work. Project03
receives compiler delivery, and optional package delivery receives a
separately scoped source assignment after API approval.

## Version history

- 2026-12-19 v0.1 — Carry the original Option/Result proposal and historical
  `try!` idea into a staged typed-consumer capability at Duncan's request.
