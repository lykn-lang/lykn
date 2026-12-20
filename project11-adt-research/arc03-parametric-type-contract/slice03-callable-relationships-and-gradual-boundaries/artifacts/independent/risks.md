# S03 independent design risks

2026-12-20. These are preflight questions/oracles for the integrated draft,
not findings against an unseen proposal. Baseline evidence: [replay](replay.md).
Accepted Option A and typed bind remain fixed; `:where` is future design space.

1. **Definition checking must precede use.** Check a generic body with fresh
   rigid parameters. `identity<A>(x:A)->A` may return x, but not 42, even if
   unused or only called with numbers. Fresh call inference variables must
   never specialize the declaration body. Recursive calls should retain the
   current abstract instantiation; explicitly defer polymorphic recursion.
   State treatment of mutually recursive definitions, captures and early,
   throwing and finalized normal exits.

2. **Rank-1 is a value-flow policy as well as signature syntax.** Each direct
   generic call gets fresh arguments; a stored callback must have a complete
   monomorphic callable instance. Decide how a named generic value becomes
   that instance through expected context, how aliases are treated, and what
   happens when no complete expectation exists. Do not implicitly generalize
   arbitrary bindings. A monomorphic closure capturing an enclosing abstract
   A is not automatically a universally quantified callback; distinguish those
   cases rather than banning all useful closures or admitting higher rank.

3. **Callback variance and dynamic compatibility are different rules.** Specify
   parameter contravariance/result covariance only for admitted safe types;
   nominal mutable applications remain invariant. A broad `:function` offers
   no A-to-B relationship. Do not use `:any` as a covert top/bottom to make
   unsafe callback or container conversions type-check. Known incompatible
   callback input/output types must fail before execution and remain rejected
   when assertions are stripped. Deliberate dynamic invocation needs its own
   stated guarantee and boundary.

4. **Missing evidence and conflicting evidence must stay separate.** Work
   identity, map, map-error, and-then and fold through known input, expected
   output, callbacks, all-success/all-error alternatives and throws. A success
   supplies no E; a throw supplies no result. Include nested missing arguments
   and error conversion using map-error before and-then. Both normal fold exits
   must determine one result; do not silently invent a union or any.

5. **A callable type is not an effect summary.** The captured-alias witness
   mutates a container from a numeric callback without receiving that container.
   Specify invalidation after calls, nested argument-evaluation order, captured
   and stored aliases, and the limits of any trusted callable summary. Track
   owner, discriminant and current nested payload facts separately. Returning
   a pre-existing container after a callback needs re-established payload facts
   or an explicit dynamic result; the callback's signature alone cannot justify
   preserved mutable payload validity.

6. **Revalidation and stripping need an honest contract.** A typed bind cannot
   cast a wrong initializer into a right one. The current dynamic-bind and
   foreign-write witnesses succeed unsafely after guard removal. A fact whose
   only justification was a stripped guard must not be advertised as an
   unconditional runtime guarantee. Explain what authored validation survives,
   what fresh reconstruction establishes and when later effects invalidate it.
   Checking a token/tag alone proves neither a type argument nor a callback
   relationship. Erased abstract A supplies no runtime predicate by magic.

7. **Delivery remains broader than the local type relation.** A generated
   TypeScript callable declaration is not trusted Lykn imported-result proof.
   Preserve S04's module/version decisions and real receiving compiler owners.
   The Chapter 10 progression must retain configuration, REST/cache/web UI and
   helper relationships, label future syntax clearly and isolate runnable
   release controls. CA-04 needs supported examples plus actual HTML/EPUB
   review, not just source presence. Do not smuggle future `:where`, dispatch,
   constraints, optional packages or publication into a callable acceptance.

No material conflict with the accepted S02 contract has yet been established.
Review these questions against the integrated draft before turning them into
findings or closing CA-01–05/PT-03/05/06/07.
