---
project: project11-adt-research
arc: arc04-local-parametric-adts
status: planned
version: "0.1"
planned-release: null
depends-on: [arc03-parametric-type-contract]
related: [project03-language-evolution]
---

# Local parametric ADTs

Deliver parameterized type declarations and concrete instantiations usable
in a single Lykn compilation unit. This is the first engineering milestone
of the accepted parametric type contract, illustrated by Option and Result
with distinct payload types. Independent acceptance must establish the
agreed type guarantees in both native and public compilation and real
consumers. Project03 owns the compiler implementation; Project11 owns
the requirement, proof mapping and composition acceptance.

## Candidate delivery slices

| Slice | Usable result | Dependencies |
| --- | --- | --- |
| S01 declaration representation and validation | Type parameters, scope/arity/duplicate diagnostics and type-constructor identity reach the actual reader, classifier and resolved type representation required by the accepted design. Preserve prior nonparametric declarations and relevant raw/interop boundaries. | Arc03 accepted contract and current local owner/case source facts |
| S02 instantiation and construction | Construct and use concrete parameterized types, including the agreed inference or explicit instantiation path. Verify incompatible payload rejection and zero/fielded cases, nested and recursive admitted types, and legacy controls. | S01 and applicable local nominal/guard behavior |
| S03 qualified matching and selected payloads | Resolve cases and substituted field types in patterns and admitted typed boundaries; validate the agreed narrowing, exhaustiveness and owner/instance identity, including wrong-owner and open-value controls. | S02, relevant Project11 exhaustiveness contract |
| S04 checks, representation and local compiler composition | Verify native/public checked and stripped consumers, actual static/runtime distinctions, correct JS/TS representation and size behavior, formatter/reader/guide and paired Book examples. Audit all affected compiler routes within their supported boundary. | S01–03, Arc03 runtime/declaration policy |

Open receiving slices against the current accepted source and agreed
contract. The implementation should preserve type parameter relationships
rather than encoding generic payloads as an undifferentiated dynamic type.
When runtime evidence cannot establish a parameterized claim, the accepted
dynamic/foreign-boundary policy governs. The generic ADT identity, constructor
and pattern rules must compose with existing qualified nominal semantics.

Design can proceed beside ongoing Project03 implementation. Production
work consumes the specific accepted local ADT identity, type guards and
exhaustiveness inputs it needs, with no blanket prerequisite on unrelated
compiler work. Cross-module generic metadata and general callable
composition belong to Arc05.

## Version history

- 2026-12-19 v0.1 — Identify local parametric ADT delivery as a bounded
  downstream capability following the type-system contract.
