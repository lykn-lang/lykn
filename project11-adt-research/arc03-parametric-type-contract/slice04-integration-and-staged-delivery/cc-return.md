# CC return · PT-04

## Proposal

Keep the accepted S01 v1 interface and mutable producer behavior intact. Propose a separately versioned v2 wire schema with exact closed type nodes, retaining `runtimeAbi` as an independent runtime ABI. Every defining owner record has an explicit producer profile. `lykn.adt.v1` pairs with mutable payload; `lykn.adt.v2` pairs with `outer-case-frozen`. Reexports preserve the original owner and profile. Mixed graphs never gain envelope-wide capability.

V2 adds closed builtins, lexical type-parameter binder IDs, nominal owner applications with ordered type arguments, and rank-one function signature nodes. Reject free/duplicate binders, wrong generic arity, unresolved owners, unknown type nodes and unsupported ranks. Trusted imported helper result proof remains separate from the graph schema: producer-checked callable signature and all normal exits, applied result owner, exact import/reexport route and matching runtime instance are required.

## Pinned evidence and state

Release source is pinned at `c2fdff160fb5e300373de03630dc3b5181bb5b9a`. Native `TypeRegistry` uses bare names and has no imported ADT graph. Public `lykn()` takes `{strict}` only; the per-compilation public owner context is not a package interface. Public fielded ADT cases currently have writable/configurable payload properties, despite frozen namespaces and zero-field singletons. No v2 interface/ABI was found. No compiler verification was run for this CC.

Project03 Arc06 LI-01 owns accepted v1 imported graph/ABI implementation, not v2. The receiving scopes are L0 migration, L1 binders, L2 construction, L3 match/guard, F1 frozen producer, C1 rank-one callables, C2 callbacks, M1 v2 graph after LI-01, M2 helper proof, M3 package compatibility and activation rehearsal, then R1 prelude and R2 propagation under their dependencies. Arc06 LI-02 selective-emission comparison and LI-03 package/JSON composition stay independent. No activation, release, default, or implementation is proposed here.

## Falsifiers

Reject if metadata can mint a profile without artifact/graph binding; v1/v2 profile and runtime ABI disagree; reexports or distinct loader instances alter/collapse owner identity; unsupported mandatory v2 imports execute before rejection; frozen case mutation succeeds; payload referents are cloned/deep-frozen; generic substitutions confuse shadowed binders or argument order; helper proof survives an unproved dynamic edge; or native/Public and checked/stripped outcomes differ.
