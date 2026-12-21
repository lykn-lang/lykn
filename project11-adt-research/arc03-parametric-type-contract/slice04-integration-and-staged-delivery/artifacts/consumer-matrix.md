# PT-04 consumer matrix

The current column describes only pinned release `c2fdff16`. Required outcomes are proposed acceptance criteria, not delivered behavior.

| Producer / consumer | Current evidence | Proposed outcome |
| --- | --- | --- |
| legacy v1 → legacy reader | Native registry is name keyed; no cross-module graph. Public local namespace exists; fielded payloads remain mutable. | Preserve old behavior and old-old control. |
| v1 → new reader | No interface negotiation found. | Accept conservatively. Keep mutable-payload profile; do not freeze incoming cases or infer capability. |
| v2 → new reader | No v2 ABI or frozen fielded case at pin. | Require exact v2 wire and explicit trusted profile per defining owner. Runtime ABI and profile must agree. |
| required v2 → old reader/writer | No package compatibility handshake found. | Reject at package selection before any producer module effects. |
| same owner through alias/barrel | Accepted S01 designs owner preservation; imported interface graph is not present at pin. | Preserve original OwnerRef, runtime token and per-owner profile; validate actual reexport ABI names. |
| same source, distinct loader instances | No cross-module identity proof found. | Separate resolved owner instances and tokens, including query/fragment variants; reject cross-owner use. |
| generic owner/application | Native registry keys names; pinned public local owner context does not establish imported generic graph. | Preserve lexical binder IDs, closed type nodes, owner application arity and ordered arguments across aliases/reexports. Reject unresolved/free binders and arity mismatch. |
| generic callable/helper | Accepted S03 callable decision is design, not shipped feature. | Keep rank-one signature; trust imported result only with M2 producer check, exact graph route and same runtime import. |
| checked/stripped; native/Public | Release source has native and Public paths; this CC did not run compiler commands. | Static accept/reject and diagnostics agree across supported paths/modes. Runtime v2 freeze remains in both; stripping does not restore mutability. |
| JS/TS consumer | Existing declarations do not establish accepted imported ADT profile. | V2 declaration marks tag, brand, and payload readonly. Real TS checks must prove narrowed fields, generic applications, aliases and rejected writes. Raw JS remains dynamically checked by frozen runtime shape. |
| package with mixed profiles | No profile negotiation found. | Apply each defining owner's profile independently. Exclude only truly unreachable optional dependencies. Reject unsupported imports before execution, including unused static imports. |
| JSON/spread/clone/`assoc` | Accepted S01 says serialized/copied data loses owner identity. | Revalidate and reconstruct through the owner; do not promise identity round trip or recursive freezing. |

## Proposed behavior oracle

| Case | Expected result |
| --- | --- |
| v1 producer consumed by new reader | Value remains mutable and receives no immutable capability. |
| v2 owner in checked and stripped build | Case is frozen before escape. Check all own keys/descriptors, `Object.isFrozen`, extension, prototype, assignment, deletion and redefinition. Test strict and sloppy JS assignment. |
| shared payload reference | Referent mutation through another alias remains visible; outer case stays frozen. Owner reconstruction creates a replacement case. |
| zero field | One frozen singleton per evaluated owner/case instance, preserved through aliases and reexports. Distinct module instances remain distinct. |
| v2 to old reader | Package selection rejects before a producer top-level effect; pin down diagnostic and prove no effect. |
| mixed profile graph | Keep v1 and v2 owner records distinct. An unreachable optional package can remain unselected. A required unsupported import rejects. |
| reexport/import graph | Actual runtime binding, imported OwnerRef, generic arguments and per-owner profile agree through each exact specifier. Missing/stale ABI export rejects. |
| generic owner applications | Ordered arguments substitute by binder identity; same-spelled shadowed parameters remain distinct; wrong arity or free binder rejects. |
| helper result | Checked Lykn producer's normal exits establish declared applied result; callbacks preserve it only under accepted rank-one rules. JS helper, dynamic call, cast, missing profile and broken reexport do not. |
| module identity | Same bytes under distinct loader resolution produce distinct owners; cross-owner constructor/pattern use rejects. |
| TypeScript consumer | Valid v2 cases narrow and read correctly; tag, brand, and payload assignment reject. Legacy v1 mutability remains as declared. |
| serialization/dynamic boundary | Forged tag, cast, raw mutation, clone and `assoc` do not establish ownership; validated reconstruction restores it. |
