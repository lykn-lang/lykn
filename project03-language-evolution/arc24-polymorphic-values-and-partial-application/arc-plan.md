---
project: project03-language-evolution
arc: arc24-polymorphic-values-and-partial-application
status: planned
version: "1.0"
planned-release: unassigned
---

# Polymorphic values and partial application

Preserve a declaration's justified type parameters when a programmer
names an immutable singleton or supplies part of a callable's arguments.
The motivating examples are [one stored None at two types](../arc21-lexical-composition/slice04-acceptance-and-teaching/artifacts/local-type-evidence.md)
and [a reusable error adapter](../../project21-functional-composition/arc02-generalised-composition/slice04-applied-composition/artifacts/partial-polymorphism.md).

```clojure
(bind missing Option:None)
(bind wrap (partial ConfigError:InvalidValue "retries"))
```

The first alias keeps the declared scheme until explicitly specialised.
For the generic library error, supplying a path leaves the reason type
open. These are target examples. A general `partial` design still needs
the S03 review. Do not generalise a mutable cell, an arbitrary unresolved
expression or a captured value whose type is already fixed.

## Inputs and slices

Use [Arc23](../arc23-local-type-derivation/ledger.md) by accepted criterion.
The initial comparison is pinned at [249ab927](../arc21-lexical-composition/release-249ab927.md).
Refresh and regrade it before implementation. Do not wait for unrelated
package releases. Open each slice only when its named inputs hold.

| Slice | Deliverable and dependency |
| --- | --- |
| S01 | With LD-01, specify where declared quantifiers survive and where a use specialises them. Demonstrate why shared mutable storage and arbitrary expressions cannot acquire new quantifiers. |
| S02 | After S01 and LD-02, admit immutable zero-field aliases and inline uses. Remove, reorder and duplicate uses at two types and repeat through another alias. Check identity, explicit specialisation and illegal invocation. |
| S03 | With S01 and checked callable contracts, compare prefix capture against explicit closures. Settle the surface, exact arity boundaries, order and timing of evaluation, error timing, receiver policy, defaults, rest, effects and unsupported cases before coding. |
| S04 | Implement the agreed ordinary callable subset after S03. Replay zero, partial, full and excess argument boundaries. Prove capture-once and fresh invocation with changing arguments. |
| S05 | Combine S04 with LD-04 through LD-06. Exercise generic functions and constructors. Fix supplied slots, retain shared constraints and independently instantiate only residual parameters. Test concrete and caller-defined reasons. |
| S06 | Verify local and imported behaviour on both compilers. Check identity, malformed interfaces, lexical shadowing, diagnostics, emitted declarations, erasure, unused cost and the browser budget. |
| S07 | Run the saved and named retry pipelines against direct matches and explicit closures. Recheck the first failure, later cause, successful zero and callback counts. Deliver runnable examples, guides, a Book comparison and the Project21 and Project11 handback. |

## Delivery

S02 is independently useful. A project can name an absent value once
without tying it to the type of its first use. S04 and S05 deliver
separate stages of partial application. No new sequencing helper,
automatic currying, library publication or `try!` work is implied.
Use the same independent review, fresh worktrees, linear integration,
cost checks and exact CI policy as Arc23. [Acceptance ledger](ledger.md).

## Version history

- 2026-12-27 v1.0 — Queue the two preservation cases separately from local checking.
