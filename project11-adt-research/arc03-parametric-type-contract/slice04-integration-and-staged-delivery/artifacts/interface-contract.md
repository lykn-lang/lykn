# PT-04 interface contract proposal

## Pinned evidence

Inspected release source is pinned at `c2fdff160fb5e300373de03630dc3b5181bb5b9a`. Native `analysis/type_registry.rs` stores type and constructor ownership by bare names and has no imported interface graph. Native `emitter/dts.rs` does not establish imported ADT relationships. Public `packages/lang/mod.js` convenience `lykn()` takes `{strict}`; it does not expose `moduleId` or type-interface input. Public `surface-type-context.js` records local owners/cases within a compilation, not a validated package interface.

Public `classifier.js` emits a fresh owner token and namespace. It freezes the namespace and zero-field singleton. Brand and tag are non-writable/non-configurable, but fielded payload fields are writable/configurable. The pinned source has no `lykn.type-interfaces`, `typeInterfaces`, or `lykn.adt.v2` implementation. This is baseline source evidence only; no Arc04/06 delivery is implied.

## Wire revision and per-owner producer profile

Keep the [exact v1 design](../../../../project03-language-evolution/arc04-qualified-adts/slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md#version-1-interface-schema-and-validation)
unchanged. It remains a design prerequisite. Release v1 export names
exist independently of that graph. The proposed v2 wire envelope has
exactly `schema`, `version`, `currentModuleId` and `modules`. Move the ABI
field to each defining owner so one graph can express both kinds of
producer. This example represents a private, non-generic v1 owner in
a v2 graph. It deliberately exports nothing.

```json
{
  "schema": "lykn.type-interfaces",
  "version": 2,
  "currentModuleId": "pkg/reading",
  "modules": [{
    "moduleId": "pkg/reading",
    "imports": [],
    "typeDefinitions": [{
      "ownerRef": {"moduleId": "pkg/reading", "declarationId": "Reading"},
      "name": "Reading",
      "visibility": "private",
      "runtimeAbi": "lykn.adt.v1",
      "parameters": [],
      "producerProfile": {"id": "lykn.adt.producer", "version": 1, "capabilities": ["mutable-payload"]},
      "cases": [{"name": "Text", "fields": [{"name": "value", "type": {"kind": "builtin", "keyword": "string"}}]}]
    }],
    "callables": [],
    "exports": []
  }]
}
```

`runtimeAbi` remains `lykn.adt.v1` for legacy mutability and is `lykn.adt.v2` for the accepted frozen outer case. The independent `producerProfile` is required on every defining owner: v1 profile names mutable payload behavior; v2 profile names `outer-case-frozen`. Explicit profile and ABI must agree. A reexport keeps the original `OwnerRef` and profile and only remaps real namespace/token/case ESM names. Unknown fields and unsupported profile/ABI combinations reject. No envelope-wide capability promotion.

Preserve v1's exact module graph rules: logical module IDs, exact import specifiers, unique records, resolved `OwnerRef`s, actual generated ABI export names, graph rebasing to real module instances, no runtime-populated registry, deterministic validation without filesystem I/O, and no inferred owners by capitalization. V2 extends this with parameters and a closed structural type grammar:

- `{"kind":"builtin","keyword":K}` for an admitted builtin.
- `{"kind":"param","binderId":B}` for one lexically bound type parameter.
- `{"kind":"owner","ownerRef":O,"arguments":[T...]}` for a nominal owner application with ordered type arguments.
- `{"kind":"function","parameters":[T...],"result":T}` for the accepted rank-one callable shape.

Each generic type constructor and named generic function declares unique lexical binder IDs and their source names in scope. Shadowed parameters get distinct IDs. Every parameter reference resolves to exactly one binder in scope; owner applications have exactly the declared arity; argument order is significant. Reject unknown node kinds, free/duplicate binders, arity mismatch, and unresolved owners. No open record, implicit `any`, speculative union, structural owner match, higher rank, or type-level executable value is admitted by this grammar.

## Trust and helper-result proof

A compiler trusts `outer-case-frozen` only when its trusted package adapter binds the defining-owner profile to the actual compiler-produced artifact, validates the exact graph and real ABI exports, and confirms that artifact was emitted with the v2 runtime contract. Raw JS, hand-authored declarations, unattached metadata and unverified sidecars cannot claim it. V2 freezing is shallow: own enumerable tag and declared fields are non-writable/non-configurable, the complete case is frozen before escape, and owner identity/singleton semantics persist. Payload referents remain shared and mutable. Freezing proves no payload type or nested fact.

[Project03](../../../../project03-language-evolution/artifacts/parametric-delivery.md)
owns LI-01 for v1, M1 for this graph and M2 for result proof.
Project11 PG-03/06/07 reviews their composition. A new reader validates
v1 with its own decoder first. Lift only validated v1 owners to zero
parameters, v1 owner applications to empty argument lists, and the ABI
to each definition with the mutable profile. Preserve real export names.
No helper evidence appears during this lift. Never downgrade a failed
v2 decode by retrying as v1.

### How to read a callable

Module records add exactly `callables` to v1. Owner definitions add
`parameters`, `runtimeAbi` and `producerProfile`. Ordered binder lists
hold exact `{binderId, name}` records scoped to the defining declaration.
Parameter references use that declaration's binder ID. Resolve references
before substitution. Check the same scope, regular recursion, positional
arity, builtin legality and return-only `:void` rules as in source.
Nested function nodes never introduce binders.

Each callable is exactly `{callableRef, name, parameters, signature}`.
The reference uses the defining module and declaration IDs in the
callable namespace. The signature is a function node. An ADT export
keeps the v1 fields. A callable export is exactly
`{name, callableRef, valueExport}`, naming the actual ESM binding at
that boundary. Reject collisions across both export kinds. Require a
unique resolved chain to the exact original value, including re-exports.
Reject cycles without a defining binding. Do not duplicate the declaration
at the barrel. Validate transitive private types without exposing them.

Choose the exact v2 profile
`{"id":"lykn.adt.producer","version":2,"capabilities":["outer-case-frozen"]}`.
For v1 require the exact profile shown in the private Reading example.
The two combinations are closed. Reject missing fields, duplicates,
unknown capabilities and any disagreement with the defining artifact.
Use version-distinct generated owner/case exports for v2 producers,
retaining one evaluated token per declaration, independent of type
arguments. Do not issue v1 compatibility aliases for a v2 constructor.
Keep the shared hidden owner-key convention and test that different
declarations and loader instances stay distinct. A fresh v2 module may
forward a v1 binding without changing its profile. Never silently
upgrade a flat declaration or select a profile by qualified use.

### What can actually be trusted?

The wire record describes a signature. Proof is separate. For the first
implementation, accept evidence from the trusted compiler/build graph
that produced the actual output, or rebuild from source to obtain it.
Bind its receipt to compiler revision, producer inputs, profile, assertion
mode, resolved dependency graph, declaration, output bytes and export
bindings. Recheck binding on consumption. A cache hit with a changed
input, graph, mode or artifact is a miss. A matching filename, hash alone
or a boolean in a downloaded file cannot confer authority. Keep the pure
compiler deterministic. The adapter owns resolution and supplies the
validated graph and associated evidence without executing the producer.
An installed artifact without trusted evidence may still be used as
ordinary JS. A requested typed import must diagnose missing evidence.

For M2, check the body once with rigid parameters and all normal exits,
including early returns and contract transformations. An assertion erased
in one mode cannot discharge the common proof. Record the result derivation
against the callable reference, including which inputs or callbacks must
carry evidence. At each call instantiate it afresh, check obligations,
and follow the runtime binding back to that same checked definition.
If the consumer cannot discharge a premise, it cannot claim that fact.
Preserve the distinction between returning a newly constructed case,
returning an argument and returning unchecked JS. See the
[acceptance examples](acceptance.md). Scope the first proof to synchronous
named functions. Async completion and propagation have separate controls.

## Compatibility and falsifiers

The supported package path must exclude old readers and writers from a
required v2 producer before any module effect. An unsupported dependency
is irrelevant only outside the resolved graph. An unused static ESM import
is still an edge. Identify the consumer, specifier, required and actual
version or missing proof, and suggest a compatible package or rebuild.
Never run the module to discover the answer. Raw JS can bypass selection.

Reject the design if a stale graph grants evidence, a re-export changes the
owner, an actual shape change succeeds, or payloads are deep-frozen or
cloned. Test genuine changes. Redefining a property identically or setting
the same prototype can succeed on a frozen object. See the
[consumer matrix](consumer-matrix.md) for the required controls.
