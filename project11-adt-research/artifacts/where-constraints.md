# Future constraints in Lykn · `:where`

**D-2612-WHER · held for design · 2026-12-20.** The operator reserved
space after the [Option A head](../arc03-parametric-type-contract/slice02-type-constructors-and-parameters/artifacts/syntax-decision.md).
This is the canonical future-work note for constraints, type classes,
traits, bounds, dictionaries and capability requirements. No feature,
reserved keyword, compiler diagnostic or release assignment exists yet.

## Keep the head readable

```lisp
(type (SortedSet T)
  :where ((:Ordered :T))
  Empty
  (Node :T value (:SortedSet :T) left (:SortedSet :T) right))

(type (HashMap K V)
  :where ((:Hashable :K) (:Equatable :K))
  Empty
  (Entry :K key :V value))
```

These sketches show placement. The second omits buckets and collision
handling. A constraint can supply an ordering operation, but it cannot
prove that an arbitrarily assembled tree is sorted or balanced. In the
proposed reading, the outer list conjoins the requirements. A capability
application in this slot would produce an obligation, never a field type.
Keep the next constructor list unambiguous by consuming exactly one list
after `:where`.

## Prefer the smallest scope that needs the operation

```lisp
(type (Tree T) Leaf (Node :T value (:Tree :T) left (:Tree :T) right))

(func (search T)
  :where ((:Ordered :T))
  :args ((:Tree :T) tree :T target)
  :returns (:Option :T)
  :body ...)

(func (maximum T)
  :where ((:Ordered :T))
  :args (:T a :T b)
  :returns :T
  :body (? (> a b) a b))

(func (save-json T)
  :where ((:JsonEncodable :T))
  :args (:string path :T value)
  :returns (:Result :string :FileError)
  :body ...)

(func (convert A B)
  :where ((:Convertible :A :B))
  :args (:A value)
  :returns :B
  :body ...)
```

Traversal needs no ordering. Ordered search needs both a comparison and
a tree built with that same ordering. Specify its construction invariant
or carry a comparator explicitly. For maximum, decide how `>` obtains
an implementation. Native JavaScript coercion cannot justify this claim.
For conversion, the relationship involves two parameters. This exposes
the limitation of inline `(type (SortedSet (T :Ordered)) ...)` and
`(type (HashMap (K :Hashable :Equatable) V) ...)`.

## When to reopen

Bring a consumer that the accepted rank-1 design handles poorly. First
write it with explicit comparator or encoder arguments. Compare that
working baseline with structural requirements, explicit or inferred
dictionaries, and nominal traits or type classes. Decide how to resolve
missing, overlapping and ambiguous instances across modules, including
two different orders for the same T. Check constraints at definitions
and calls. Require consistent equality and hashing for keys. Measure
actual JS emission, runtime dispatch, imports and browser cost, including
unconstrained code. Separate erased arguments from any runtime evidence.

Before enabling syntax, census `:where` in data, expanded macros and
existing function clauses. Compare both compilers, stripping, declarations,
old producers and consumers. Pair a Chapter 10 lesson and Guide 05 with
the chosen feature. [Arc03](../arc03-parametric-type-contract/arc-plan.md)
and [Arc05](../arc05-parametric-callables-and-modules/arc-plan.md) retain
their unconstrained first delivery unless explicitly rescoped.

For the reader's version, follow the [Chapter 10 draft receipt](../arc03-parametric-type-contract/slice03-callable-relationships-and-gradual-boundaries/artifacts/book-receipt.md)
to “When ‘Any T’ Is Too Generous”. Revisit the explicit comparison in
`maximum-by` before adopting implicit ordering.
For purity or polymorphic callbacks see the separate
[effects and higher ranks note](callback-effects.md).
