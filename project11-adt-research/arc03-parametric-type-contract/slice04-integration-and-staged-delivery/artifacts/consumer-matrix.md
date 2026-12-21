# PT-04 consumer matrix

Current observations refer to release `c2fdff16`. References to S01
describe the earlier design. All proposed outcomes require future tests.
Here v1 and v2 refer to producer behaviour unless marked as wire versions.
The [interface proposal](interface-contract.md) defines their combinations.

| Producer / consumer | Current evidence | Proposed outcome |
| --- | --- | --- |
| v1 → old reader | Both local routes retain writable payloads. | Preserve original execution as the control. |
| v1 → new reader | No interface negotiation found. | Preserve the mutable profile. Never freeze incoming cases. |
| v2 → new reader | No v2 ABI or frozen fielded case at pin. | Require exact v2 wire and explicit trusted profile per defining owner. Runtime ABI and profile must agree. |
| required v2 → old reader/writer | No package compatibility handshake found. | Reject at package selection before any producer module effects. |
| assertion modes | Native supports checked and stripped builds. Public strictness is a separate choice. | Compare static judgments on all supported routes. Stripping never restores mutability. |
| JS/TS consumer | Declarations alone cannot establish the producer profile. | Mark tag, brand and payload readonly. Check narrowing, generic applications, aliases and rejected direct writes with strict TS. Runtime freezing protects the object even when consumers bypass those declarations. |
| package with mixed profiles | No profile negotiation found. | Apply each defining owner's profile independently. Exclude only truly unreachable optional dependencies. Reject unsupported imports before execution, including unused static imports. |

## Tests that distinguish the contracts

| Case | Expected result |
| --- | --- |
| v1 producer consumed by new reader | Fielded payloads retain writable descriptors. Zero-field singletons stay frozen. No new capability follows. |
| v2 owner in checked and stripped build | Case is frozen before escape. Check all own keys/descriptors, `Object.isFrozen`, extension, prototype, assignment, deletion and redefinition. Test strict and sloppy JS assignment. |
| shared payload reference | Mutation through another alias remains visible. The outer case stays frozen. Reconstruct through the owner to replace the case. |
| zero field | One frozen singleton per evaluated owner/case instance, preserved through aliases and reexports. Distinct module instances remain distinct. |
| v2 to old reader | Put a visible top-level effect in the real producer. Require the version diagnostic and prove the effect never ran. |
| mixed profile graph | Keep v1 and v2 owner records distinct. An unreachable optional package can remain unselected. A required unsupported import rejects. |
| reexport/import graph | Actual runtime binding, imported OwnerRef, generic arguments and per-owner profile agree through each exact specifier. Missing/stale ABI export rejects. |
| generic owner applications | Substitute ordered arguments by binder identity. Keep shadowed parameters distinct. Reject wrong arity or free binders. |
| helper result | Require all normal exits, actual binding and discharged call obligations. Reject proof from a JS declaration, dynamic lookup, cast, missing profile or broken re-export. |
| module identity | Compare loader-distinct URLs for the same bytes. Require distinct owners and reject cross-owner use. |
| TypeScript consumer | Valid cases narrow and read correctly. Reject direct writes to v2 tag, brand and fields. Preserve v1 writable declarations. |
| serialization and dynamic boundaries | Forged tags, casts, JSON, spread and `assoc` confer no owner evidence. Validate and rebuild through the original constructor. |
