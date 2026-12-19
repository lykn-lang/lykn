---
project: project11-adt-research
arc: arc05-parametric-callables-and-modules
status: planned
version: "0.1"
planned-release: null
depends-on: [arc03-parametric-type-contract, arc04-local-parametric-adts]
related: [project03-language-evolution, project07-core-library-research]
---

# Parametric callables and module interfaces

Deliver type relationships across generic function calls, typed callbacks
and real module boundaries. A consumer must be able to transform the
successful payload of an operation while retaining its error type. For
example, map(Result<A,E>, A -> B) -> Result<B,E> describes a relationship,
not a selected Lykn syntax. The type-system, inference, runtime checking
and module metadata policies follow the accepted Arc03 contract.

## Candidate delivery slices

| Slice | Usable result | Dependencies |
| --- | --- | --- |
| S01 generic callable signatures and instantiation | Define and call functions parameterized by types, checking declared argument/return relationships and the agreed explicit/inferred type instantiation. Separate actual gradual/dynamic boundaries from statically known relationships. | Arc03 callable contract, Arc04 local types and applicable formal/return guards |
| S02 typed callbacks and composition | Verify higher-order transformation, sequencing and folding relationships across type parameters, including callback variance/constraints only where the accepted contract requires them. Test independent success and error parameters and wrong callback/result types. | S01 |
| S03 parametric module interface and declaration delivery | Extend the actual accepted imported ADT interface, identities and package ABI with generic signatures and type constructor information; verify aliases/reexports, JS and strict TS consumers and loader-instance boundaries where relevant. | S01–02 and accepted Project03 Arc06 LI-01 imported owner and interface contract |
| S04 complete typed consumer pipeline | Compose actual local and staged module consumers on both compilers. Verify retained type information, intentional rejection, dynamic/foreign limits, checked/stripped and selective emission; pair Book and guide examples. | S01–03 and relevant Project03 build/package proofs |

Project03 retains compiler and module/build implementation ownership.
The earlier imported ADT work is an input to the generic interface, so
the accepting plan must identify the exact shared metadata and declaration
contracts to extend. Avoid independently inventing an alternative module
identity system.

The eventual behavior must demonstrate that explicit type relationships
survive through user-defined functions, callback signatures, imported
types and declarations. Use the concrete Option/Result and file/decoder
witnesses from Project11/Project07 as discriminating controls. The runtime
and parameter inference policies remain those agreed in Arc03.

## Version history

- 2026-12-19 v0.1 — Reserve callable composition and generic module
  interfaces as the next delivered capability after local parametric ADTs.
