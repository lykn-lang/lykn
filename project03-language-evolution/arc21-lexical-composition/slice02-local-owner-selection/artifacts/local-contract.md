# Local composition contract

[Reviewed choices](owner-review.md) · [Three-family trial](../../../../project21-functional-composition/arc02-generalised-composition/slice02-three-family-selection/artifacts/automatic-trial.md)

## The library author names one operation

```lykn
(type (Decision Reason Value)
  :constructors ((Approve :Value value)
                 (Decline :Reason reason))
  :implements ((>>= and-then)))

(func (and-then E A B)
  :args ((:Decision :E :A) decision
         (:function (:A) (:Decision :E :B)) next)
  :returns (:Decision :E :B)
  :body
  (match decision
    ((Decision:Approve value) (next value))
    ((Decision:Decline reason) (Decision:Decline reason))))
```

A declaration can refer forward to the local generic function. It
must identify a unique checked implementation. Both the constructor
clause and the two mapping lists are syntax lists. An array literal
cannot fill their role. The key `>>=` in a declaration identifies
the operation even when the consumer spells it via an alias.

Compare Decision E A with Decision E B. The first slot stays E.
The second changes from the input accepted by the continuation to
the payload it returns. That slot is determined by the relation among
the three types. Reordering the function's generic parameter list
preserves the relation. Different slots must remain distinct in the
generic signature even when a consumer gives them the same type.
A concrete call can keep the same payload type throughout.

## The consumer opts in by name

```lykn
(import "@lykn/fp" (>>> >>= >=>))
```

For this local slice, the compiler supplies the named bindings at
that exact source specifier and erases the import. Select a subset
or name a local alias, for example `(alias >>= flat-map)`. There is
no package installation or runtime provider for this opt-in. Ordinary
providers retain their normal meaning. Check shadowing and source
order before selecting a built-in shift. A failed selected call is
a diagnostic. A type declaring a mapping alone never changes the
meaning of a shift.

The initial automatic profile supports a direct top-level immutable
alias, for example `(bind selected >>=)`. A generic helper can use
that alias. Hold local alias declarations inside let or do, standalone
operator values, namespace or mixed imports, and dynamic or incomplete
slot evidence. Ordinary function bindings can still shadow imported names.
Operator import aliases must map to supported ASCII JavaScript identifier
spellings after Lykn identifier conversion. This restriction is local
to the operator profile.

| Use | What the caller supplies | What the compiler emits conceptually |
| --- | --- | --- |
| `(>>> f g)` | Two compatible unary stages | A saved function evaluating g on f's result |
| `(>>= wrapped g)` | A proved applied owner and a matching continuation | A call to that owner's checked implementation |
| `(>=> f g)` | A unary stage producing the owner and a continuation | A saved function applying the implementation to f's result and g |

Capture the stages once in source order. Each invocation calls the
first stage once. The implementation controls invocation of the second.
A nearer local with the implementation's spelling cannot redirect the
call. No registration, runtime tag search, second author declaration
or package lookup participates.

## Engineering and documentation handoff

The public Rust AST changes. A caller constructing
`lykn_lang::ast::surface::SurfaceForm::Type` explicitly supplies the
new `implements` field, empty for a plain declaration. Update exhaustive
field patterns or use `..`. The non-exhaustive `NameRes` has new
intrinsic roles. These changes belong in the 0.6 API inventory.

Keep LC-03 and GC-03 open for imported evidence, interface validation,
module consumers, diagnostics and erasure across boundaries. Preserve
the dedicated Book section on threading, forward composition and
contextual composition in the teaching handoff. Include the direct
bind form and the changing middle slot as worked examples. This
contract alone establishes no library laws or package delivery.

LC-04 owns the public syntax and compiler API audit, guide updates,
and runnable examples under the source tree. GC-04 owns the consumer
walkthrough and its dedicated Book section. Coordinate with the source
review before describing imported evidence as available.
