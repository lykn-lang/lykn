# Arc05 binding semantics and hygienic emission closing report

## Delivered capability

Arc05 carries one settled binding policy across the native and public
compilers. An admitted binding-pattern `_` discards its value and `_value`
can be a normal name. Distinct Source spellings identify distinct bindings,
even when they map to the same physical JavaScript spelling. The compilers
preserve lexical scope and lifetime, reserve names for generated storage and
keep public data keys and export names stable. The normal public Source
entry points carry occurrence identity through serialization before emission.
Raw/lax kernel input retains the physical-name contract.

## Composition

[CC replay](artifacts/bs09-composition.md) exercised the accepted source at
`1081f5a7` with native exact-spelling, real CLI and public expander/fragment
checks. The independent release replay composed the policies in one Lykn
specimen. Its checked and stripped native outputs, native kernel JSON emitted
by the public writer, direct public Source and its serialized output returned
`[[1,7],41,99,8,2,102,[5,6],41]`. This observes both exact names, the generated
helper control, foreign underscore, named underscore binding, discarded
effects, threading and catch rest behavior. A fragment resolved a fixed
external independently. Two diagnostic controls, retry after those failures
and the lax physical-name case also passed.

The release candidate includes GitHub's later workspace module resolution.
The independent nested member build and dist replay exercised real imports
alongside binding hygiene and checked ownership of the staged paths. The
full repository gate on that prospective tree passed 1,952 Rust tests,
1,660 JS/Lykn tests with 73 steps, and 482 documentation tests.

The [independent exact-tree verification](cdc-verification.md) accepted the
composition, cold embedded delivery, workspace module tests and browser
package. Gzip measured 62,649 bytes against the 81,920-byte cap. The fresh
classic browser distribution matched the S08 in-app browser artifact, and
the ESM inputs were identical. The independent S08 browser runtime receipts
therefore apply to this integration.

The local merge is `8a9a4e74db06e3e1ae5e2ceea7a469e53fa0f43a`, with the
tested tree `372ee31e3e8406759a8af6159ffd63968a791a5b`. Its first parent
is the fetched GitHub release `f0504067475ba9772b7a861082e1bab8774624e3`.
Its second parent is the accepted task commit
`1081f5a77e42afbc927d35eca63c9f920cf09798`. After committing, the cited-path
gate passed for 64 documents and 601 historical paths. The clean local
release is eight commits ahead of the fetched GitHub tip.

## Slice walk

| Slice | Delivery |
| --- | --- |
| [S01](slice01-public-source-discards/cdc-verification.md) | Public Source discards, including the original R01 nested catch-default witness. |
| [S02](slice02-native-binding-discards/cdc-verification.md) | Remaining admitted native catch, loop, callable, method and grouped discard forms. |
| [S03](slice03-public-binding-discards/cdc-verification.md) | Corresponding public forms with existing signature/admission boundaries documented. |
| [S04](slice04-discard-aware-declarations/cdc-verification.md) | Discard-aware declarations through actual TypeScript, CLI and package consumers. |
| [S05](slice05-native-generated-name-hygiene/cdc-verification.md) | Native compiler-generated name protection through real consumer routes. |
| [S06](slice06-public-generated-name-hygiene/cdc-verification.md) | Public generated-name protection and a bounded native threading watch. |
| [S07](slice07-native-exact-source-binding-emission/cdc-verification.md) | Exact native Source identity, lexical lifetimes and checked/stripped/JSON behavior. |
| [S08](slice08-public-exact-source-binding-emission/cdc-verification.md) | Exact public Source identity through both public entrances, fragments, serialization and delivered browser/embedded packages. |
| S09 | Deferred design candidate for SIMPLE multi-clause defaults/rest. S02 and S03 own the currently verified diagnostic disposition. |
| [S10](slice10-native-threading-keyword-occupancy/cdc-verification.md) | Executable native threading keyword reservations, with ordinary keyword data preserved. |
| [S11](slice11-public-catch-grammar/cdc-verification.md) | Public catch binder grammar parity for the accepted native legacy/ordinary boundary. |

The [arc plan version history](arc-plan.md#version-history) records the sequence
changes, including S10 before S07 and S11 before S08. The [retrospective](cdc-retrospective.md)
records follow-through for later typed-owner and API work.

## Original Arc04 S03 responsibilities

The [retired S03 carry-forward map](../arc04-qualified-adts/slice03-local-qualified-nominal-core/slice-plan.md#current-role-historical-execution-record-and-carry-forward-map)
and [historical ledger](../arc04-qualified-adts/slice03-local-qualified-nominal-core/ledger.md)
retain the original work and acceptance evidence. Iteration 22 remained
unexecuted. The native and public discard deliveries preserve their original
scope and negative evidence through BS-01–04. BS-05–08 and BS-10/11 supply
generated and exact Source naming plus the necessary keyword and catch
consumer boundaries.

| Original criterion | Disposition and owner |
| --- | --- |
| LC-01 | Retains its independent protected-host baseline acceptance at `5caf3d87`. |
| LC-02 | Receives the exact-emission prerequisites from BS-07/08 and BS-09. Typed owner/case identity stays open with Arc04 S08/S09/S11. |
| LC-03 | Nominal values, runtime descriptors and namespaces stay open with Arc04 S11. |
| LC-04 | Qualified pattern, guard and effect behavior stays open with Arc04 S10/S11. |
| LC-05 | Qualified APIs and declaration behavior stay open with Arc04 S08/S09/S12 and Arc06 LI-01/04. |
| LC-06 | Private ADT initialization purity stays open with Arc04 S13. |
| LC-07 | Qualified-feature migration and production checks stay open with the delivery slices, Arc04 close and Arc06 LI-03. |
| LC-08 | BS-09 supplies the binding composition handoff. Arc04 local close and Arc06 LI-05/06 still own the qualified/module/library and human review gates. |

## Downstream routing

- [Arc04](../arc04-qualified-adts/ledger.md) receives the accepted
  binding prerequisite. Its qualified ADT criteria retain their own
  acceptance.
- [Arc06 LI-04](../arc06-adt-modules-and-library-integration/ledger.md)
  receives the exact native range `a170be58..698a6ece`, public catch range
  `698a6ece..83050baf` and public Source range `83050baf..1081f5a7`.
  The audit inputs include emitted JS, checked/stripped and kernel JSON
  behavior, diagnostics, artifact/subpath boundaries and affected guides.
  LI-05 keeps any resulting guide/book edits and explicit human review.
- [Project07](../../project07-core-library-research/project-plan.md)
  retains the library and ADT specimen, LLM guide evidence, book checks and
  operator source-shape review. Its JSON/YAML gates keep their own evidence.
- [Arc03](../arc03-protected-host-intrinsics/ledger.md) retains the native
  catch-default protected-host follow-through. The other reader, CLI
  maintenance, I4 diagnostic and warm-cache items keep their existing owners.
