# What a constructor promises

**Accepted by Duncan · 2026-12-20 · IM-05.** Fully freeze the outer
case object by default under a versioned producer contract. This
supersedes the open choice in the [research return](../closing-report.md).
The [release evidence](controls.md) describes today's separate baseline.

## One value, one stable outer shape

Every constructor covered by the new nominal contract finishes the
case before letting a reference escape. Tag and declared fields remain
own enumerable data properties, non-writable and non-configurable.
Keep the existing hidden owner identity and zero-field singleton
semantics. Close the object to extensions. No caller can add bookkeeping,
replace the prototype, replace or delete a field, or redefine the tag.
Check the complete descriptors and attempted operations as well as
`Object.isFrozen`. A sloppy JS assignment can fail silently.

The same rules cover monomorphic and parameterised declarations, local
and exported constructors, expanded forms, aliases and re-exports.
Both compilers must agree with assertions on and stripped wherever
those modes are provided. Reject statically known writes to the outer
case. Dynamic writes face the same runtime object. Keep ordinary JS
objects under their owners' control. Construct a replacement through
the owner, optionally retaining it in a mutable binding. A record copy
does not reconstruct the owner.

A payload reference stays put. Its referent can still change through
another alias or a callback. Preserve that sharing without recursively
freezing or cloning. Check nested facts again after opaque effects.
Keep S03 invariance, erasure, validation and open-value fallbacks.
No new proof follows from a frozen shape, a tag or a token alone.

## Compatibility is selected by the producer

Preserve installed writable producers and the legacy flat path until
explicit migration. Adding a qualified reference elsewhere in a module
must never select a new mutability policy. Consumers neither freeze
incoming cases nor infer a capability from inspection. Require trusted
versioned producer evidence and keep its meaning separate from schema
revision and nominal identity.

Retain old/old controls. New readers of old producers keep conservative
mutation rules. Block unsupported old readers or writers of new packages
at package selection and test the raw JS risks. New/new requires readonly
declarations, diagnostics, real frozen objects and graph agreement.
Rehearse [migration](migration.md), measure candidate costs and test
supported hosts before activation. S04 owns the staged design. No
compiler default, release number or publication changes with this decision.
