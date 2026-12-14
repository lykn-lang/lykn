# Exhaustiveness contract

**Decision recorded 2026-12-14.** The Operator agreed that surface `match`
checks closed ADTs uniformly, and that open JavaScript values require explicit
fallbacks. This record specifies the evidence for a closed subject and the
future acceptance cases. Implementation is on hold. The
[compiler audit](../arc01-adt-capability-audit/slice02-exhaustiveness-audit/closing-report.md)
records the behavior of 0.6.x at `904b13a5`.

## When a subject is closed

The compiler needs two facts at the point of the match. It must resolve one
ADT owner and have evidence that the subject belongs to that owner's declared
variant family. The default coverage domain is the full declared family.
Narrowing to fewer variants requires a separately specified proof. Pattern
spelling alone supplies neither a subject membership fact nor a reason to
narrow the domain.

| Value source | Evidence usable by the checker |
| --- | --- |
| Direct construction | A statically resolved constructor call or zero-field constructor value establishes the owner of the value it produces. Use lexical binding identity to resolve the constructor. A dynamic call with an unknown result stays open. |
| Local binding or other value flow | An immutable alias preserves evidence carried by its initializer. A join preserves a closed owner when every possible result carries evidence for the same owner. Scope, rebinding, mutation and foreign calls must preserve each fact it relies on, or the affected fact expires. The checker may classify unproved value flow as open. |
| Function, pattern or JavaScript boundary | A parameter, result or extracted value is closed when supported static checking proves owner membership or an explicit check establishes it on that path. Runtime evidence counts only when its check is retained in all build modes covered by the contract. A source annotation backed solely by a removable check or the current tag-only check leaves the input open. |
| Resolved module imports | A trusted compiler interface provides owner, cases, fields and linkage to the actual producer's runtime identity. The imported binding must resolve through that interface to a constructor, known ADT value, or checked result. Aliases and re-exports preserve the original identity. An ordinary ESM import, an emitted TypeScript declaration or a matching tag label alone leaves membership open. |
| Foreign values and copies | Treat `:any`, arbitrary JS objects, raw JSON, dynamic reads and copies without retained provenance as open. Explicit validation and reconstruction via the owning constructor establishes an ADT value for subsequent matches. A property named `tag` supplies no owner evidence. |

For nested patterns, establish the domain of each field the proof depends on.
A constructor arm that binds its entire payload can cover that variant even
when the payload is open. A literal filter, another constructor, or a shape
constraint covers only part of the payload unless the checker can prove
coverage of the field's domain. A declaration describes a mutable payload's
intended type. It is insufficient evidence for a later read if intervening
writes can invalidate that type. The proposed owner/case proof relies on the
specific invariants recorded by Project03. [Qualified ADT design](../../project03-language-evolution/arc04-qualified-adts/slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md) · [Imported interface work](../../project03-language-evolution/arc06-adt-modules-and-library-integration/arc-plan.md)

This rule admits closed ADT evidence only where the compiler can establish it.
Legacy layouts and accepted but undelivered module interfaces require
verification before the checker can rely on their guarantees. The Book's
Boolean example remains a tracked decision about how to establish and check a
finite primitive domain. Seeing the two Boolean patterns does not establish a
Boolean input.

## Coverage and diagnostics

For a closed ADT subject, every possible variant and its relevant payload
patterns must have coverage. An incomplete match is a compile error even when
its result is discarded. An unguarded wildcard or irrefutable binding can
cover the remainder. Naming each variant is the usual choice when adding a
variant should make the compiler ask the caller for a decision.

For an open subject, every surface `match` requires an explicit unguarded
catch-all. A structural pattern can test and extract fields, and its failure
must reach a caller-chosen branch. The fallback can return a default or error,
or throw with application context. A conditional match with intentional
nonselection belongs in `if-let` or `when-let`. Constructor pattern
resolution is still required wherever that pattern form is used. Raw
JavaScript shapes can be handled with structural patterns and a fallback.

A guarded clause contributes no guaranteed coverage. A structural pattern
covers only the values that satisfy its shape. In reachability diagnostics,
the checker warns about a fallback only when preceding arms provably cover
its entire domain. Keep the
defensive runtime unmatched check for values outside the established domain.
Normal exceptions from evaluating the subject, reading properties, running
guards or executing a selected arm still propagate.

## Applicable routes

The same rules apply after macro expansion to each surface `match`, including
module-level statements, function statements and returns, bindings, call
arguments and other nested expression positions. Native `check` and `compile`,
file compilation during build and staging, the public source compiler and its
staged and browser deliveries must agree on acceptance, diagnostic category
and the missing coverage. Host-specific diagnostic rendering may differ.
Checked and assertion-stripped modes apply the same static rules. Raw kernel
entrypoints have their own contract.

## Acceptance before a delivery decision

The owning implementation plan includes the
[Lykn Book delivery requirement](../project-plan.md#lykn-book-delivery). Teach
the closed and open cases together and reconcile the compiler chapters with
the delivered route coverage.

A future delivery plan must cover these cases on the real applicable routes:

| Witness | Required behavior |
| --- | --- |
| Complete and incomplete match on one known local ADT, in every audited position and after a real macro expansion | Complete succeeds. Incomplete rejects with the missing variant or a specific missing payload case. File and package routes preserve that decision. |
| Guard-only coverage and a guard followed by its unguarded fallback | Guard-only rejects when the domain remains uncovered. Fallback is reachable without a false warning. A truly subsumed duplicate remains diagnosable. |
| Plain JS object, absent-property object, null and matching structural controls | Open match requires an explicit catch-all. The catch-all executes for unmatched values and receives no false unreachable warning. Conditional matching retains its nonselection behavior. |
| Imported alias or re-export, unrelated type with the same spelling, raw ESM and a copied tagged value | Closure follows the resolved owner and its runtime contract. Matching names or object shapes alone never supply membership. Import cases require the corresponding Project03 interface delivery. |
| Nested closed field, open field, and a mutable field with an invalidated fact | The proof recurses only through a supported field domain. Covering an entire field through an unrestricted binding remains valid. Uncovered payloads require a suitable remaining arm. |
| Checked and stripped builds and the actual public, staged and in-app consumers | Diagnostics agree for the same supported surface source and interface inputs. An invalid foreign value is handled at the explicit boundary or by defensive failure, consistent with the representation contract. |

The change introduces compile-time errors for some sources that currently
compile. Before enforcement, an implementation plan must inventory affected
Lykn sources and Book examples, choose how to migrate them, and verify the
result through the supported delivery routes. Compiler semantics, module
interface delivery and package integration stay with their existing owners.
This decision selects no implementation strategy, release or library API.

## Version history

- 2026-12-14 v1.0 — Record the Operator's uniform coverage and explicit
  fallback decision, the admissible subject evidence, and representative
  acceptance cases.
