# One owner, one continuation

[LC-02](../slice-plan.md) · [GC-02](../../../../project21-functional-composition/arc02-generalised-composition/slice02-three-family-selection/slice-plan.md)
· [Consumer import trial](../../../../project21-functional-composition/arc02-generalised-composition/artifacts/lexical-imports.md)

## Proposed source for review

[CDC readback](owner-selection-readback.md) · [Independent verification](owner-selection-interim-verification.md)
· [Runnable controls and release differences](../../../../project21-functional-composition/arc02-generalised-composition/slice02-three-family-selection/artifacts/comparison.md)

Only the new clause needs a syntax decision. The functions remain
ordinary checked local definitions. The three implementations need
distinct names when declared in a single module. Separate library
modules can each use the name `and-then`.

```lykn
(type (Option T)
  :constructors ((Some :T value)
                 None)
  :implements ((>>= join-option)))

(type (Result T E)
  :constructors ((Ok :T value)
                 (Err :E error))
  :implements ((>>= join-result)))

(type (Writer T)
  :constructors ((Note :T value :string notes))
  :implements ((>>= join-writer)))
```

The outer list holds mappings. The inner pair associates the operation
with a binding. A plain type needs no capability clause. Use ordinary
syntax lists for the clause, its entries and the function signature.
Limit this trial to one operation. Reject a repeated clause, duplicate
operation, unknown operation, non-name reference or malformed pair at
the offending form. The operation key denotes the language operation
independently of any local variable called `>>=`. The right side refers
to the exact lexical binding. It must not fall through to a similarly
spelled JavaScript name.

## Which slot may vary?

Consider a library where a decision’s reason comes first. The following
works with a **named** function at d0ef1e3d.

```lykn
(type (Decision Reason Value)
  :constructors ((Approve :Value value)
                 (Decline :Reason reason)))

(func (and-then E A B)
  :args ((:Decision :E :A) decision
         (:function (:A) (:Decision :E :B)) next)
  :returns (:Decision :E :B)
  :body
  (match decision
    ((Decision:Approve value) (next value))
    ((Decision:Decline reason) (Decision:Decline reason))))
```

Compare the outer applications of Decision on the input and output.
The first argument is the same type variable throughout. The second goes
from A to B. The callback takes A and produces exactly the return type.
In Result, it is the first argument that varies. No parameter name or
position identifies the payload independently of that relation.

| Family | Input | Callback | Output |
| --- | --- | --- | --- |
| Option | Option A | A → Option B | Option B |
| Result | Result A E | A → Result B E | Result B E |
| Writer | Writer A | A → Writer B | Writer B |
| Decision | Decision E A | A → Decision E B | Decision E B |

## Proposed checks

1. Collect local owners and generic function signatures before checking
   mappings so the author can declare the type first. Resolve a single
   local, immutable function binding in the same module. Reject a missing,
   ambiguous, shadow-substituted, imported-only or unproved target in this
   local profile. Require the body to pass its normal generic checks.
2. Compare the signature structurally using the identities of binders and
   owners. Require two arguments, a unary function in the second position
   and a single result. For an owner of arity n, start with n distinct
   universally bound variables on the input. Replace exactly one with a
   fresh output variable. Require the callback input to be the replaced
   variable and its return type to be the full result. Preserve the
   remaining variables at the same positions. Refuse specialisations,
   duplicated variables and independent changes to a second slot.
   Enforce this on the generic declaration even if a particular call
   happens to have A and B instantiated to the same type.
3. Use the proven nominal owner of the first operand for `>>=` or the
   proven result of the first stage for `>=>`. Unproved operands cannot
   select an owner. Reject an incompatible second stage at the call.
   Preserve lexical shadowing. A selected operator with bad arguments
   must not mutate its input by falling back to shift assignment.
4. Lower to the bound implementation with normal evaluation order.
   Derive the saved function by evaluating the first and second stage
   expressions once, left to right. Each invocation evaluates the first
   stage once and passes its result and the saved second stage to the
   selected binding. The library decides whether to call the continuation.
   Do not move stage expressions into the saved closure or insert an
   owner registry.
5. A valid signature constrains the types. It cannot establish the
   semantics of None, error propagation, identity, associativity or
   Writer’s note order. Keep direct-versus-derived behavioral controls.

## Implementation boundary at d0ef1e3d

Native declaration parsing in `crates/lykn-lang/src/classifier/forms.rs`
and Public `packages/lang/type-constructors.js` currently refuse an
extra clause. Check the tolerant binding projection in the latter
alongside strict decoding. Native `analysis/parametric_construction.rs`
collects signatures in `collect_callable_signatures`, checks bodies in
`check_callable_bodies` and unifies callable types in `unify_callable`.
Public `packages/lang/expander-core.js` builds `genericFunctions` before
`instantiateCall` and the generic body checks. Keep the declaration
relation separate from instantiating an individual call. A caller’s
chosen types alone cannot prove the generic relation.

Only the author contract is under review here. Lexical opt-in is already
chosen. The earlier alternative-provider trial proves that a module
specifier alone cannot authenticate an operator. Local selection needs
a trustworthy lexical binding and a fail-closed handling of missing
evidence. Reserve interface transport for LC-03 and GC-03.
