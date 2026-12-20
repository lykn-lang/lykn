# Which evidence survives naming a value?

A binding can give a value another name without changing its family. A
binding can also give a *different* value the same name. Correctness turns
on resolving those two cases, including in nested matches. The first
extension is deliberately limited to **resolved local qualified fielded
construction and immutable local value aliases**.

## What the release knows

At lang release/0.6.x `746202ca`, in `crates/lykn-lang/src/analysis/`:

- `local_types.rs` gives declarations and constructors distinct unit-local
  identities (`OwnerRef`, `CaseRef`). Same spelling need not mean same type.
- `lexical_owners.rs` resolves owner names and namespace aliases in lexical
  scope. `observe_qualified_call` records calls by structural locator.
  `associate_qualified_pattern_producer` associates the **receiver of a
  direct call** with qualified pattern occurrences. An occurrence is a
  lookup key. A pattern spelling cannot establish its subject's owner.
- `match_subject.rs::prove_subject` needs that direct call or a separately
  recognized bare constructor. An identifier alone falls out of the fresh
  proof. `ProducerScope`, `visit_sequence` and `shadow_surface_declaration`
  already handle declaration order, shadowing and invalidation. Surface
  BindGroup updates its supplied scope directly. Surface Let clones it.
  Take care at the final declaration shadows in `observe_forms` and
  `visit_sequence`. Blindly clearing a name there can erase the fact just
  installed. For raw grouped expressions preserve exactly the completed
  bindings that the enclosing sequence exposes.
- `analysis/mod.rs` applies coverage to proved subjects and preserves a
  root-only compatibility path for unproved forms. Direct simple `:any`
  parameters have a separate fallback rule. Preserve both paths. Do not
  count a root compatibility diagnostic as new evidence.

## A transfer rule for S02

1. Use the actual post-expansion occurrence and resolved lexical binder.
   Include the unit, containing function and structural path. A shared
   expansion span, textual name or matching JavaScript identifier is
   insufficient. Derive facts at the existing owner and scope walks.
2. Accept a qualified initializer only when its precise call resolves to
   the active local namespace and a valid fielded case. Reuse existing
   arity, declaration, producer and reserved-tag exclusions. A namespace
   alias such as `family = Left` lets us resolve `family:Node`. It is
   different from a value alias such as `copy = original`.
3. Resolve each initializer in the language's real lexical environment.
   Install a fact only after successful initialization of a simple
   immutable name. Respect existing TDZ and forward-use rules. Transfer
   across sequential grouped bind and scoped let entries, preserving
   completed group members and restoring the outer environment on scope
   exit. A name introduced by a parameter, pattern, destructure, loop,
   catch or declaration blocks any older fact for that name, including
   when the new value has no proof.
4. At a retained match, recover the subject's owner independently of the
   arms, including when all arms belong to a *different* family. Check
   the entire declared family even for a singleton observed outcome.
   A guard can fail. A guarded arm alone cannot close coverage. Preserve
   structural-pattern treatment, warning categories and the runtime throw.
5. Decline unsupported producers, mutable cells, opaque evaluation, deferred
   captures, copies, foreign JS, annotations alone, imported helpers,
   zero-field values and joins in this increment. Apply existing later
   invalidation to tentative proofs before issuing diagnostics. If an
   intervening effect could invalidate evidence and preservation is not
   established, drop the affected fact. Never erase the independent direct
   `:any` obligation. No added inference from type spelling or emitted
   declarations.

For S02, a write proved to touch only a payload field leaves a protected
qualified owner and discriminant intact. Never assume a field still has
its constructor-time type. Decline unmodeled calls and escapes pending
S05. A later extension may retain each fact for which it separately
establishes stability. Keep producer invalidation, rebinding and mutation
of the already produced instance distinct.

## Four facts with different lifetimes

| Fact | What survives a second name | Counterexample or later owner |
| --- | --- | --- |
| Owner membership | A proved qualified instance keeps its hidden owner token | [Fresh namespace alias](controls/two-families-fresh.lykn) rejects Right's Node, while the [named chain](controls/two-families.lykn) currently passes check and reaches the defensive throw. |
| Discriminant stability | A qualified tag is non-writable and non-configurable | [Legacy alias write](controls/legacy-tag.lykn) changes the ordinary tag and defeats both arms. Keep this representation out of S02. S03 separately proves frozen singleton identity. |
| Payload facts | The owner alone says nothing about the current payload | [Qualified alias write](controls/by-reference.lykn) changes a numeric payload to a string. Both modes print new. The payload is writable and configurable, even though the tag is protected. S05 owns invalidation and revalidation. |
| Static instantiation | No type argument is established by this proof | Project11 PT defines substitution and joins. PA-03/06 must exercise generic fields and invariant writes. PG-07 and Project03 Arc06 LI-01 own imported helper evidence. |

These runtime observations use the pinned CLI's checked and stripped
emissions and Deno 2.9.6. They establish representation limits, without
establishing that arbitrary JS objects can be trusted.

## Entry to enforcement

Resolve [D-2612-QLTM](statement-let.md) before trusting statement-position
let. Re-run the census after that repair. Exercise the same witness as a
call argument, initializer, return and root in both modes. Include grouped
bindings, shadowed aliases, same-spelled owners, captures, defaults,
guard-only rows, writes, opaque evaluation and unsupported controls.
Compare actual prospective diagnostics against the pinned input IDs and
baseline, including previously rejected files. Explain each changed
decision before activation. A candidate inventory alone cannot authorize
a blanket migration. Preserve the [reader handoff](routes/em01-book-analysis.md).
