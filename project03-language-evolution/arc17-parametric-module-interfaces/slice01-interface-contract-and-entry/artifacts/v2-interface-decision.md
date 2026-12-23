# M1 decision · what a typed import buys

Use the exact [PT-04 wire contract](../../../../project11-adt-research/arc03-parametric-type-contract/slice04-integration-and-staged-delivery/artifacts/interface-contract.md)
and its [consumer obligations](../../../../project11-adt-research/arc03-parametric-type-contract/slice04-integration-and-staged-delivery/artifacts/consumer-matrix.md).
[Version 1](../../../arc04-qualified-adts/slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md#version-1-interface-schema-and-validation)
remains a distinct decoder. The [matrix](compatibility.md) is normative
for design and testing. Its cells still need implementation evidence.

## Follow one binding

A client imports `Receipt` twice, once by its defining name and once as
`Bill` through a barrel. Both routes lead to the same declaration in
installation A. A third import resolves identical source from installation
B. Keep the precise resolved module identity, including query or fragment.
The first two imports must share a case and token at runtime. The third
must differ. Never mint a fresh token at a barrel, on each use, or for
each type argument. An anonymous compilation has fresh local identities
and cannot advertise stable cross-module evidence.

The pure compiler takes a resolved graph. Look up the current module's
exact literal specifier, then its target's normalized exported name,
then bind that entry under the import's lexical identity. An ordinary
value shadowing it remains ordinary. Preserve the actual binding names
from the immediate boundary. Follow the reference to its original
definition for type checking. Require a unique resolved ESM origin at
the adapter, allowing several paths to that same binding. A cycle must
reach an actual definition. Never infer a reexport from equal spellings.

## Read a graph

1. Decode the exact envelope for its wire version. Reject missing or
   extra members, duplicated keys before object conversion, duplicate
   records or edges, a missing current unit, and unsupported versions.
   For object APIs require data records and dense arrays. The host
   caller supplies trusted inert data. Never evaluate a producer or a
   graph expression. Do not retry a failed v2 decode as v1.
2. Index the entire reachable graph before resolving references. Enforce
   exact import targets, unique logical and physical exports, case and
   field names, declaring module equality and visibility. Resolve private
   dependencies without exporting them. Reject orphan records, invented
   forwarding edges or dangling field refs. Include every static import
   even if its local binding is unused.
3. Lift only validated v1 owners into zero-parameter definitions, and
   v1 field references into zero-argument applications. Carry original
   mutable ABI, names and tokens. The v1 lift introduces no callable
   relationships. In v2 the module gains `callables`, each owner gains
   `parameters`, `runtimeAbi` and `producerProfile`, and the envelope
   drops the graph-wide runtime ABI. No other shape extension is implicit.
4. For each type or callable use its own ordered binder table. A parameter
   key is the defining module, declaration namespace, declaration ID and
   binder ID. Require unique names and IDs within that table. Reject
   unbound parameters before substitution, including a reference that
   happens to be valid in a sibling declaration. Reused local ID 0 in
   two different definitions does not equate them. Redeclaration or
   capture by a nested function is invalid.
5. Accept only builtin, param, owner and function nodes exactly as
   specified. Resolve owner refs and check positional arity first. Check
   supported builtins, return-only void, regular recursion and rank one.
   For example, substituting `string` into `Receipt<T>` rewrites T in
   its fields and callback signatures. It cannot rewrite a different
   declaration's T. Handle recursion by references and a visited set,
   never by unbounded textual expansion. A use gets a fresh instance.
   A stored function remains monomorphic under C1 and C2.
6. Distinguish callable and owner namespaces. The new callable record
   and export must refer to an actual unique ESM binding. Public names
   and emitted bindings cannot collide across kinds. Respect native
   and Public identifier conversion and physical JS equivalence. Keep
   field and constructor arities even for unselected paths.

## Separate producer behavior from the wire

| Defining ABI | Exact producer descriptor under wire v2 | Consequence |
| --- | --- | --- |
| `lykn.adt.v1` | `{"id":"lykn.adt.producer","version":1,"capabilities":["mutable-payload"]}` | Fielded cases stay writable. Preserve the old frozen singleton. |
| `lykn.adt.v2` | `{"id":"lykn.adt.producer","version":2,"capabilities":["outer-case-frozen"]}` | Freeze the whole outer case before escape. Payload referents stay shared. |

V2 wire can describe either ABI, including a generic owner with the
mutable ABI. It never changes the producer default. Use the actual
versioned token and case exports and the shared hidden brand key.
Forwarding a v1 producer through a v2 module preserves its ABI. Do not
emit v1 aliases for v2 producers. Reject profile mismatches even if
the visible names are plausible. The selected frozen profile supplies
no fact about the contents of a referenced payload.

## Place the trust decision at the build boundary

The loader adapter resolves actual installations and compiler inputs
without importing code. From the same successful build, bind the compiler
revision, all producer and macro inputs, assertion mode, profile,
resolution edges, actual output bytes, declaration and export bindings
to the graph. Recheck that association on every reuse. Treat any change
as a miss. Rebuild from authoritative inputs or diagnose before returning
a typed program. An unauthenticated JSON file, a matching digest alone,
a type declaration, a claimed capability or a previously evaluated
global cannot confer evidence. Raw JS remains usable as ordinary JS.
An explicit typed import cannot fall back to that path.

Project03 M2 owns proof of all normal exits of the exact exported
function and the obligations its inputs discharge at each call. M1
cannot close an exhaustive match just from a helper signature. M3
owns managed old-client selection and full compatibility rehearsal.
No historical compiler can be retrofitted by new metadata alone.
A rejection identifies the consumer, specifier, requirement, observed
version or missing evidence, and a compatible rebuild or selection.
