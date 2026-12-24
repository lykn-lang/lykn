---
project: project11-adt-research
arc: arc05-parametric-callables-and-modules
status: closed
version: "0.19"
planned-release: null
depends-on: [arc03-parametric-type-contract, arc04-local-parametric-adts]
related: [project03-language-evolution, project07-core-library-research]
---

# Parametric callables and module interfaces

**Closed and [promoted](promotion.md).** [All seven criteria](closing-report.md) pass at
compiler `c69dbae3` and Book `34fc767`. Both hosted checks passed.

## Prior intake

[Local component promoted](ledger.md). The v1 prerequisite passed. M1
has [accepted readers](../../project03-language-evolution/arc17-parametric-module-interfaces/slice02-versioned-graph-readers/closing-report.md).
[Producer verification](../../project03-language-evolution/arc17-parametric-module-interfaces/producer-promotion.md) passed CI. [M1 consumers](../../project03-language-evolution/arc17-parametric-module-interfaces/closing-report.md) [passed CI](../../project03-language-evolution/arc17-parametric-module-interfaces/consumer-promotion.md). [M2](../../project03-language-evolution/arc18-imported-helper-evidence/promotion.md) passed CI at compiler `6f2774dd` and Book `d305b49`. [M3](../../project03-language-evolution/arc19-module-compatibility/closing-report.md) passed privately for one rebuilt 0.6 graph. [Immutable default activation](../../project03-language-evolution/arc20-immutable-adt-default/promotion.md) passed hosted checks at compiler `438fdc2a` and Book `d805d824` after all seven packages were rebuilt. The review below retained the PG-07 finding until both corrections passed.

## Acceptance assignment · 2026-12-23

Duncan authorized Autonomous Mode for the remaining ADT acceptance
after [Arc20 promotion](../../project03-language-evolution/arc20-immutable-adt-default/promotion.md)
on compiler `438fdc2a` and Book `d805d824`. Both hosted checks passed.
Use the [review prompt](cc-prompt.md) and [ledger](ledger.md). Receive
S01–04 from Project03. Reconcile PG-01–07 on the integrated pair,
including default immutability, stale products and open subjects.
The primary coordinator owns canonical evidence and Git. Luna 6 High
CC exercises the combined graph and Sol 6.1 High CDC independently
judges it. Preserve denominators and distinguish a missing required
fallback from an incorrect assertion of helper provenance. Repeat
affected controls on any scoped correction, with Project03 retaining
compiler ownership. Keep broader language policy, general legacy
migration, R1/R2, package publication and further integration separate.

## Prior assignments

**S02 assignment.** [C2](../../project03-language-evolution/arc16-local-parametric-callables/slice02-higher-order-calls/slice-plan.md) follows the promoted C1 pair. Retain module obligations separately.

[Private C1 review](ledger.md) accepts named definitions, direct calls
and exact storage. C2 owns the next local callback evidence.

**S01 assignment** · [Project03 Arc16 S01](../../project03-language-evolution/arc16-local-parametric-callables/slice01-rank-one-definitions/slice-plan.md)
owns C1 in the authorized private pair, with Luna 6 High implementation
and independent Sol 6.1 High verification. Receive direct named functions
and monomorphic storage here. Keep C2 callbacks and imported proofs open.

First delivery is unconstrained. Before adding bounds, traits or dispatch,
reopen [D-2612-WHER and the `:where` design](../artifacts/where-constraints.md).

**Coordination with [Project03 Arc10](../../project03-language-evolution/arc10-adt-subject-evidence/arc-plan.md).**
Local propagation can preserve a fact after a call only when the callable contract establishes it. Prove the actual producer and result using Project03 Arc06 LI-01 before carrying imported evidence through an alias. A declaration-only JavaScript helper remains unproved. Keep rejection and valid re-export controls.
This dependency concerns PG-03 and PG-07. Contract design can proceed in parallel.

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

## Definition checking and imported evidence

S01 checks a generic body once with abstract parameters, including an
uncalled invalid definition. Then use the same identity function at two
different types in one module. S02 composes map, map-error, and-then and
fold with distinct success and error types. Reject a callback that returns
the wrong family or changes the error type implicitly, even if the observed
runtime branch would skip it. Keep these static checks under stripping.

**S03 begins with a type-interface v2 decision.** The accepted
[version-1 schema](../../project03-language-evolution/arc04-qualified-adts/slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md#version-1-interface-schema-and-validation)
rejects extra fields and describes only builtins and resolved ADT owners in
fields. Work with Project03 Arc06 LI-01 on a versioned extension for scoped
parameter identities, applications, generic function and callback signatures,
substitution, and the origin of result evidence. Evaluate retaining runtime
ABI `lykn.adt.v1` independently. Freeze the reader/writer compatibility
matrix before implementation. Include current v1 and v2 inputs, unsupported versions,
unbound parameters, wrong arity, stale graphs and aliases through a barrel.
An unsupported interface must never silently supply a trusted type.

**Trusted helper returns need their own proof.** Assign the receiving
Project03 scope at the interface decision. LI-01 establishes the imported
owner and cases. For an exhaustive match on a helper call, also require a
body-checked result or an applicable check retained in every claimed mode
and linked to that producer. Apply the [closure contract](../artifacts/exhaustiveness-contract.md)
separately to owner membership and payload facts. Contrast an imported
constructor, a checked helper and an ordinary JS function with only a
declaration. The last remains open. Repeat through aliases, reexports and
distinct loader instances. S04 gates the typed pipeline on both proofs.
Pair Chapters 10 and 16 with this comparison and Chapter 14 with the JS
boundary. Cover the first callable change when S01 ships.

## Version history

- 2026-12-23 v0.19 — Integrate the accepted pair and record deployment.

- 2026-12-23 v0.18 — Accept PG-01–07 and AD-08 on the private correction pair.

- 2026-12-23 v0.17 — Open the integrated Arc05 acceptance review after both hosted checks passed.

- 2026-12-23 v0.16 — Record M3 promotion, immutable constructors and the private library rebuild.

- 2026-12-23 v0.15 — Record the private M3 rehearsal and separate default activation.

- 2026-12-23 v0.14 — Promote M2 and narrow M3 to the current pre-release graph.

- 2026-12-23 v0.13 — Record the verified imported helper subset and retain the M3 package comparison.

- 2026-12-22 v0.9 — Receive LI-01 and resume M1.
- 2026-12-22 v0.8 — Record C2 promotion and the LI-01 prerequisite.
- 2026-12-22 v0.7 — Accept the private C2 handoff.
- 2026-12-22 v0.6 — Record C1 promotion and start S02.
- 2026-12-22 v0.5 — Accept the C1 private pair.

- 2026-12-22 v0.4 — Start S01 after corrected private local acceptance.

- 2026-12-19 v0.3 — Coordinate PG-03 and PG-07 with the local subject evidence work.

- 2026-12-19 v0.2 — Separate definition checking, versioned type metadata,
  runtime ABI and the evidence for closing an imported helper result.

- 2026-12-19 v0.1 — Reserve callable composition and generic module
  interfaces as the next delivered capability after local parametric ADTs.
