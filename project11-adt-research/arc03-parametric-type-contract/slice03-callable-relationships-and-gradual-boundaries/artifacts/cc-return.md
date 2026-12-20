# Proposed close · callable relationships and gradual boundaries

**Design return · 2026-12-20.** This proposes answers for S03 review. It is
not an accepted language decision, implementation result, or canonical ledger
close. The three assigned files are ready for the arbiter and independent
Sol review.

## Proposed decisions

- Quantify proper-type parameters at the outer head of a named function:
  `(func (identity A) :args (:A x) :returns :A :body x)`. Check each body
  with rigid parameters before calls are considered. Each direct call
  instantiates freshly from its arguments, callback context, and expected
  result.
- Use `(:function (:A) :B)` for a unary callback type at one monomorphic
  instance. Use ordinary contravariant-input / covariant-result function
  subtyping only where an explicit safe subtype relation exists; otherwise
  require exact types. Keep mutable nominal containers invariant.
- Scope the proposal to rank 1. A generic function may instantiate at
  different call sites; an arbitrary binding is not implicitly generalized,
  and a callback cannot require a polymorphic function. A monomorphic closure
  may capture A without becoming universally polymorphic. Recursive calls
  retain the declaration's abstract parameters. Defer polymorphic and mutual
  recursion.
- Gather constraints from arguments, callbacks, result expectations and all
  normal branch results. Throws add no result type. Keep missing evidence,
  conflicting evidence, and explicitly dynamic `:any` distinct. A conflict
  reports the parameter and both source origins; unresolved parameters name
  their owner slot and receive a typed-bind or annotation correction.
- Treat callback signatures as relationships, never as effect summaries.
  Existing Arc10 alias/storage rules invalidate affected owner/payload facts
  after writes or escapes, including a callback that mutates a captured alias
  without receiving the container. Owner membership and current payload
  validity remain separate.
- Keep static checking active in checked and stripped builds. Runtime
  assertions may validate concrete boundaries; stripping removes those
  guards, so no runtime type-argument or payload proof may depend on a guard
  that is absent. Matching a tag or a JS declaration alone establishes no
  imported Lykn owner or generic relation.
- Preserve the accepted S02 design position for a possible `:where` clause,
  such as `:where ((:Ordered :T))`. S03 accepts no constraint grammar or
  semantics.

See the [callable contract](callable-contract.md) for definitions,
worked signatures and boundary rules, and the [callable matrix](callable-matrix.md)
for helper-by-helper falsifiers and repairs.

## Evidence boundary and open decisions

Reviewed the S03 prompt, plan and ledger; accepted S02 syntax decision and
construction matrix; S01 controls; release Skill and Guides 00, 05 and 06;
Arc10 mutation/escape close; Optional Option/Result API proposal; and the
private Chapter 10 draft progression through parameterized types, config
decoding, remote data/cache/UI, and callable composition. The proposed
Chapter 10 progression keeps current executable controls separate from
future callable syntax and keeps the generic setting in the worked pipeline.

Actual release witnesses in the independent S03 preflight show that an
uncalled wrong return body passes, a callback mismatch can fail only when
executed, and `:function` proves callability without input/output
relationships. Dynamic binding assertions disappear under stripping;
foreign mutation changes payloads; captured aliases can mutate containers;
and tag-compatible unbranded values do not acquire the local owner. The
proposed generic head is not currently accepted safely: Public rejects
`(func (f A) ...)`, and native panics in the binder before a diagnostic. The
arbiter's [release-control receipt](release-controls.md) carries
the exact probes. None of these outcomes are presented as support for the
proposed callable contract.

The following remain decision or delivery work, not closed claims:

| Ledger row | Proposed work completed here | Still required |
| --- | --- | --- |
| CA-01 | Rigid definition check, fresh instantiation, direct generic uses, captures and recursion stance | Independent challenge against real controls; explicit compiler scope for safe generic heads and diagnostics. |
| CA-02 | `identity`, map, map-error, and-then, fold, callback variance, joins, missing/conflicting context and repairs | Independent substitution/tracing review and operator language decision. |
| CA-03 | Explicit dynamic vs unknown input, foreign validation, alias invalidation, invariant containers, owner/payload distinction, checked/stripped and declaration behavior | Receiving compiler must implement and reproduce actual positive/negative cases in native and Public routes. |
| CA-04 | Paired private Chapter 10 lesson reviewed as an input; continuity and release/design separation recorded | Pair Book author/reviewer, real runnable examples, both HTML and EPUB render review, and guide updates in receiving slices. |
| CA-05 | Proposed findings and residual boundaries recorded | Sol 6.1/high independent review and arbiter integration are still outstanding. |

S04 retains trusted import identity, declaration/version rules and any
reification decision. Project03 owns parser, analyzer, runtime, Public and
declaration implementation scopes. Project11 owns the type contract and
consumer acceptance. Optional packages and propagation remain with their
own API/implementation gates; this report does not activate them.

No production, Book, compiler, package, guide, planning tree, Git metadata or
commit was changed by this design return. No Python, mock, fake harness,
network write, new dependency or implementation was used. The matrix is a
proposed acceptance set, not a replay of a generic implementation. Mark no
canonical CA row closed until the independent review and receiving evidence
exist.
