# Alternatives and trade-offs

Read this initial comparison with the [measured controls](controls.md)
and [decision to review](../closing-report.md). Existing singleton claims
refer to qualified instances. Locking just the declared descriptors is
the narrowest field-only intervention. Freezing additionally forbids
extensions. The wider guarantee is the one proposed for review.

The decision under study is whether changing a case field should require constructing a new case. The current ABI remains in force during research. This is not approval to freeze cases or infer purity.

## Status quo: writable fielded cases

**Evidence.** `test/forms/public-adt-exports.test.js` asserts writable payload descriptors and an actual update for a public fielded case. `test/forms/public-adt-subject-evidence.test.js` observes a write through an alias. Qualified guards reject a corrupted typed field at a later typed boundary. Arc10 and accepted S03 explicitly distinguish stable owner identity from mutable payload validity.

**Benefits.** Existing JS and Lykn update patterns work. Identity and alias observations are stable in the familiar mutable-object sense. No extra copy is needed to update a field.

**Costs.** Any alias or foreign callback can invalidate payload facts; checker reasoning must keep mutable generic instances invariant and invalidate evidence after writes/escapes. Type annotations cannot establish that a value remains valid after arbitrary mutation. The callback Book example is a concrete witness.

## Make own case fields read-only in descriptors

Possible mechanism: create non-writable/non-configurable own field descriptors while leaving object extensibility as-is. This prevents replacement/deletion of declared fields in ordinary JS but still allows adding extra properties unless the object is also made non-extensible. It does not deeply freeze nested field values.

**Benefits.** Narrower runtime contract; conveys field replacement prohibition in descriptors. It may preserve unrelated expando properties if that is intentionally allowed.

**Costs.** It is observably incompatible with current writable descriptor assertions and in-place mutation examples. Preventing replacement but allowing added properties can surprise consumers and does not make the value a sealed record. Strict/sloppy assignment differences remain. Needs explicit semantics for accessor redefinition, delete, prototype changes, and legacy producers.

## Shallow `Object.freeze` on every constructed case

This is the smallest plausible “immutable case by default” runtime change. It makes own properties non-writable/non-configurable and prevents extensions. Existing zero-field values already are frozen; the public test demonstrates fielded values are not.

**Benefits.** Strong direct protection for the case shell; identity becomes stable against ordinary field replacement. Aliases to that exact object cannot mutate its fields through assignment. Semantics are familiar to JS consumers.

**Costs.** This is still a breaking runtime ABI change. Strict callers may throw; sloppy callers may silently fail. It does not freeze the reachable object graph or defend against preexisting aliases to nested values. It does not substitute for type validation or a static effect system. It changes S03 counterexamples, but it cannot justify purity: a callback may mutate another reachable object, invoke setters, mutate a nested field, or perform foreign effects. Each constructor lane and export route must agree.

**Copying/update interaction.** Consumers must extract fields and call the case constructor again. This creates a new outer identity; aliases stay on the old value. Constructor-based updates may be straightforward for declared fields but there is no evidence here for a generated `with` updater. Copying the outer object with spread/`Object.assign` also needs to reapply owner branding correctly; copying shape alone is not a valid Lykn owner.

## Recursive/deep freezing

Could recursively freeze reachable plain objects/arrays, use a library, or define type-directed recursion.

**Benefits.** Potentially prevents ordinary writes further into a traversed graph.

**Costs.** “Deep” is underspecified for cycles, shared subgraphs, `Map`/`Set`, `Date`, typed arrays, buffers, class instances, accessors, functions, DOM/host objects, proxies, cross-realm objects, and objects intentionally owned by another subsystem. Traversal can be observable or unsafe through getters/proxy traps. Freezing shared input mutates its behavior for all aliases; cloning first changes identity and may fail for unsupported values. Generic fields typed `:any` and foreign objects make a universal deep guarantee untenable without a narrower accepted domain and ownership policy. No implementation or performance claim is evidenced.

## Copy-on-construction or defensive copying

Copy payloads when building a case, then freeze the result.

**Benefits.** Could isolate a case from later mutations to caller-owned input for copyable values.

**Costs.** Which types are copied, by what operation, and what identity semantics are retained? `structuredClone` changes references, rejects/functions or host objects, and can produce new identities. Selective copying still leaves aliases and types it skips. This is an ownership feature, not a small descriptor change. It cannot be presumed for foreign producers or mixed versions.

## Effects, ownership, and static read-only types

An effect discipline could describe writes/captures; ownership or borrow rules could constrain aliasing; a read-only type view could restrict Lykn writes while retaining mutable JS objects.

**Benefits.** Targets the actual proof question more directly than freezing: whether a payload fact survives calls, aliases, or escape. A static view can coexist with mutable objects elsewhere.

**Costs.** Callback function types currently say nothing about purity. Accepted S03 leaves effect tracking and ownership as future work and mandates invalidation around opaque calls/captures/escapes. A read-only static annotation alone cannot stop JS writes, dynamic aliases, or stripped runtime assertions. This is a larger type-system/interface contract and is not a substitute for a concrete runtime policy where consumers need one.

## Recommendation for the research decision

Do not silently change the existing constructor ABI. First settle whether the desired guarantee is (a) read-only Lykn typing, (b) non-writable JS own fields, (c) shallow frozen case records, or (d) owned/deeply immutable object graphs; these are different products. If the goal is to stop ordinary replacement of ADT payload fields, shallow freezing is the smallest runtime candidate, but it should be treated as a breaking/default-version decision and tested across all constructor/export lanes. Keep mutable foreign-object examples to teach interop/effect invalidation. Do not claim that freezing a case makes callbacks pure or nested values immutable.
