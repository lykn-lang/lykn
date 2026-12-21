# Should ADT cases be immutable by default?

**Disposition · 2026-12-20.** [Accepted](artifacts/representation-decision.md).
The original recommendation and question below record the pre-decision review.

**Recommendation for operator review · 2026-12-20.** Yes for newly
produced nominal cases under an explicit compatibility transition.
Freeze each case at construction, shallowly. Keep ordinary JavaScript
objects under their owners' control. Preserve the current producer ABI
until that transition is designed and approved. S04 remains unopened.

[Independent review](cdc-verification.md) found no material blocker
to discussion. The [retrospective](cdc-retrospective.md) and
[ledger](ledger.md) identify the evidence and remaining gates.
The final wording clarification and generated declaration comparison
are arbiter follow-ups to the pinned review.

## The contract a reader should be able to remember

*A case keeps the fields it was built with. A field can still point to
something that changes.*

The thermometer experiment makes the distinction concrete. We froze a
real case holding a sensor. A saved number stayed 17. A saved reference
and a fresh read both reported 23. Freezing a Map as well did not prevent
new entries. The [Book](artifacts/book-receipt.md) lets readers run both.

Use the trusted constructor to build a replacement. `assoc` and a new
case printed identical JSON, yet only the constructor-built replacement
matched the qualified case. Defer implicit copying, generated updaters
and mutable escape hatches. For evolving application
state, a cell can hold the current case. For intentionally shared mutable
resources, put a clearly identified ordinary object in a field.

## Why this boundary

| Choice | What it buys | Cost or unresolved question |
| --- | --- | --- |
| Current writable cases and conservative invalidation | No migration | A caller can replace or delete the payload and add fields. Retain as the compatibility baseline. |
| Static readonly view only | Rejects visible source writes | JS and other aliases can still write. The checker cannot rely on stability after escape. |
| Lock only declared data fields | Blocks replacement and deletion | Still allows unrelated new properties and prototype changes. Prefer this only if actual consumers rely on extension. |
| **Freeze each fresh case** | Stable own data properties, no extensions, preserved identity at construction, simple JS observation | Breaks tested writes, extension and descriptor redefinition. A replacement has a new identity. Nested effects remain. |
| Recursive freeze or clone | Stronger isolation on a deliberately restricted data domain | Alters caller-owned graphs or identity. Cycles, accessors, proxies and host resources require policy. Frozen Map and Date controls already refute a blanket guarantee. |
| Effects or ownership | Could express finer-grained guarantees | A distinct language design. A map function inherits effects of its callback. Keep future research separate. |

The decision concerns the **guarantee**. A future emitter could use the
existing protected host freeze intrinsic or equivalent descriptors and
non-extensibility. Measure before choosing the mechanism. See the
[controls](artifacts/controls.md), [independent replay](artifacts/independent/replay.md),
[CC comparison](artifacts/alternatives.md), [migration inventory](artifacts/migration.md)
and [original CC return](artifacts/cc-return.md).

The existing [generated declaration](artifacts/controls.md#generated-declaration-control)
also exposes the field as writable. Changing only runtime behavior would
invite TypeScript callers to perform a write that fails.

## What the checker may learn

For a verified producer, a newly constructed case has its final own data
properties before exposure. Preserve qualified owner, tag, enumerability,
field order and the current singleton identity. Reject known assignments,
compound writes, deletes and redefinitions of a case's own slots. Show
the developer a constructor-based update. In checked and stripped output
the runtime guarantee must survive. It is part of representation, independent
of optional assertions. Check JS strict writes, reflective failure and
non-strict callers separately. A non-strict assignment may fail silently.

A proved primitive data field can keep its established value across a
callback. A proved object slot keeps only the same reference. Continue
invalidation below it and for other shared state. Enforce exact callback
types and invariant applications as [agreed](../slice03-callable-relationships-and-gradual-boundaries/artifacts/callable-decision.md).
Do not derive covariance, purity or payload validity from a freeze. The
[getter control](artifacts/probes/accessor.lykn) saw 17 then 23 through a
frozen, branded case altered before freezing. Neither an owner match nor
`Object:is-frozen` authenticates the producer's construction discipline.
An unknown JS object still needs validation. No new inferred type
arguments, fallback exemptions or stripped-runtime promises.

## Compatibility transition

1. **Freeze the language promise first.** Review whether non-extensibility
   is desired along with stable fields. Establish the affected producer
   versions, explicit legacy exceptions, migration window and diagnostics.
   Avoid a source change triggered just by adding a qualified use elsewhere
   in a file. The old flat representation has a writable tag too. Keep
   legacy-only code on its documented old path until migrated explicitly.
2. **Make the producer authoritative.** All constructors of an opted-in
   nominal declaration, including local, exported, macro-expanded and
   re-exported paths, must agree. A consumer flag must never silently
   freeze an imported value. Carry a versioned producer capability in
   trusted metadata. Do not reuse the owner symbol as a mutability flag.
   Preserve the evaluated owner through aliases. Require an explicit ABI
   decision for unrecognized metadata before enabling a new default.
3. **Rehearse coexistence.** Old producer → new consumer retains mutable
   assumptions and invalidation. New producer → old consumer may break
   writers, so prevent unsupported pairings at version selection or
   installation and test actual runtime behavior. Old/old remains the
   control. New/new must enforce readonly payload declarations, static
   diagnostics and frozen runtime descriptors. Report JS compatibility
   risks even when metadata can't stop an untyped consumer.
4. **Migrate and measure before activation.** Project03 Arc04 owns the
   representation contract, Arc06 the producer and import evidence, and
   Arc10 the local invalidation cases. Project11 Arc04 PA-03/06/07 and
   Arc05 PG-03/04/06/07 consume those proofs. Require both compilers,
   browser and native checked/stripped, real staged Lykn/JS/TS clients,
   reexports, version mismatches and the existing host-protection and
   tree-shaking gates. Compare allocation, constructor throughput, emitted
   size and live/unused bundle size on real candidate builds. No cost or
   installed compatibility estimate follows from application-level freezing.
   Pair the [Book and guides](artifacts/book-receipt.md) with those changes.

**Decision requested before S04.** Adopt this shallow guarantee as the
target for a versioned nominal producer, or preserve extensibility by
locking only the declared fields? Retain today's ABI until a transition
is explicitly approved. No release version or implementation is assigned.
