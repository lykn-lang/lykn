# Proposed callable contract

**Arc03 S03 design proposal · 2026-12-20.** This follows the accepted
[Option A and typed-bind decision](../../slice02-type-constructors-and-parameters/artifacts/syntax-decision.md).
Every callable rule below is proposed for future compiler work. Current
release evidence is separated at the end.

## Rank-1 named functions

Quantify type parameters at the outer head of a named function. A parameter
names one proper type, in declaration order:

```lykn
(func (identity A)
  :args (:A value)
  :returns :A
  :body value)
```

The body is checked once while `A` is abstract. Every reachable normal exit,
including an early return after applicable cleanup and return-contract
processing, must satisfy `A`; a call cannot repair an invalid definition. A
throwing path has no result constraint. At each direct
call, instantiate a fresh copy of the parameters and solve it from arguments,
typed callback context, and an expected result type. Calls do not share
solutions:

```lykn
(bind number-copy (identity 42))
(bind string-copy (identity "42"))
```

These calls instantiate A as `number` and `string` separately. The counterexample
is an uncalled body that returns an unrelated value:

```lykn
(func (bad-identity A)
  :args (:A value)
  :returns :A
  :body 42) ;; reject at definition, even if no call exists
```

Repair it by returning `value`, or by declaring a concrete non-generic
function whose result really is `number`. Never specialize the generic body
based on its observed callers.

Inference can also be underconstrained at the call:

```lykn
(func (empty-option A)
  :args ()
  :returns (:Option :A)
  :body Option:None)

(bind waiting (empty-option)) ;; error: no evidence for A
(bind (:Option :number) ready (empty-option)) ;; expected result supplies A
```

The call error is at `(empty-option)`, naming A and suggesting a complete
expected type. A declared return relationship inside `empty-option` does not
mean every call has enough evidence to choose a concrete A.

This is rank-1 polymorphism only. A declared generic function may be used at
different instances at different direct call sites. It cannot escape as an
uninstantiated universal value, be stored in an arbitrary binding and
generalized later, or be passed where a callback itself must be polymorphic.
It can flow into a context that asks for one concrete monomorphic callback;
that use chooses one instance. For example, passing `identity` to a
`number -> number` callback slot instantiates it there. A polymorphic callback
slot and higher-rank annotations are deferred. Recursive calls use the
declared function's same abstract parameters; polymorphic recursion is
deferred. A monomorphic closure may capture an enclosing abstract A and use
that same A, but this does not make the closure universally polymorphic. If
the closure is assigned one concrete function type, it remains at that
instance. Reusing it at another A requires a distinct closure / instantiation.

S03 does not add mutually recursive generic declaration groups. A definition
may call its own generic name recursively at the same abstract parameters.
Mutual recursion is deferred rather than inferred from sibling declarations;
any later group form needs one shared binder/checking rule and a concrete
consumer.

`:where` remains a reserved *design position* after the complete function
head. A later syntax might look like
`(func (sort T) :where ((:Ordered :T)) ...)`, but neither this example nor
constraint grammar is accepted here. S03 chooses no constraints, bounds,
traits, or constrained dispatch.

## Function types and callback flow

For the first delivery, use fixed positional inputs, exact arity, and a
single result. The input list may be empty. Exclude default, rest, overload,
generator, async and receiver-sensitive signatures until each has a consumer
and a calling convention. Leave legacy `:function` usable. It conveys
callability alone. Input and output slots require complete types. A
return-only `:void` cannot be used to solve an ordinary type parameter.

Use a monomorphic function type for a callback at one instantiation:

```lykn
(:function (:A) :B)
```

The inner list contains the unary input type; the final type is the result.
The callback's A and B refer to the enclosing named generic declaration's
binders. The callback is checked once against this contextual type. A
callback that accepts only `string` cannot occupy an `A -> B` slot when A is
`number`; repair its parameter annotation or pass an adapter that accepts A.
`:function` alone is not a typed callback relationship.

Propose ordinary function subtyping: inputs are contravariant and results
covariant. Thus a callback may accept a broader input than the slot promises,
and its result may be a narrower subtype of the promised result. This
subtyping applies only where a real subtype relation exists. Without a
declared relation, compare types exactly. `:any` is an explicit dynamic
boundary, not proof of safe variance. Mutable `Option<T>`, `Result<T,E>` and
other containers stay invariant regardless of callback variance.

For each call, solve all occurrences of each parameter consistently. A
callback may constrain A through its input and B through its result. A
concrete expected output can help solve an absent output parameter; it cannot
contradict a known input constraint. A `:function`-only callback, an untyped
foreign callback, or a tag-shaped object supplies no input/output relation.
Report a conflict at the later argument or callback, with the first
constraint as a note. If a parameter remains absent after all local evidence
is considered, report it by name and show a complete typed-bind or boundary
annotation. Do not choose `:any` implicitly.

## Normal exits and joins

For expressions with multiple exits, gather evidence only from normal exits
after applicable cleanup and return-contract processing. A throwing exit
adds none. If an `if` / `cond` has no normal value in one arm, that arm cannot
fill a generic hole. If all normal exits agree, they form one result
instance; if any two conflict, report the later source branch and cite the
earlier constraint. This keeps a `try` or `finally` implementation from
mistaking control-flow effects for a value type.

## Result relationships

All signatures are proposed sketches using S02's accepted type applications
and the function syntax above. They describe one implementation, not current
callable syntax accepted by Lykn.

### `map-result`

```lykn
(func (map-result A B E)
  :args ((:Result :A :E) result
         (:function (:A) :B) transform)
  :returns (:Result :B :E)
  :body
  (match result
    ((Result:Ok value) (Result:Ok (transform value)))
    ((Result:Err error) (Result:Err error))))
```

The first argument supplies `Result` owner, A and E. The callback consumes A
and returns B. The result is `Result<B,E>`: success changes, failure and E
are preserved. The callback runs once only for Ok. A callback expecting an
unrelated input type falsifies the input guarantee; annotate/adapt it to
accept A. An Err payload with a different owner cannot be smuggled through a
matching `tag`; validate the actual nominal family at the boundary.

### `map-error`

```lykn
(func (map-error A E F)
  :args ((:Result :A :E) result
         (:function (:E) :F) convert)
  :returns (:Result :A :F)
  :body
  (match result
    ((Result:Ok value) (Result:Ok value))
    ((Result:Err error) (Result:Err (convert error)))))
```

Success and A are preserved; only Err is passed to the E-to-F callback.
Calling the callback on Ok falsifies the case guarantee; move it into the
Err arm. A callback that returns another type falsifies the output
relationship; return F or choose an explicitly typed conversion.

### `and-then-result`

```lykn
(func (and-then-result A B E)
  :args ((:Result :A :E) result
         (:function (:A) (:Result :B :E)) next)
  :returns (:Result :B :E)
  :body
  (match result
    ((Result:Ok value) (next value))
    ((Result:Err error) (Result:Err error))))
```

The callback may change the success type to B, but it must return the same
Result owner and the same E. A callback returning `Result<B,F>` where F is
unrelated falsifies preservation. Repair by applying `map-error` to one side
with an explicit E/F conversion, then sequence; do not invent an implicit
error union or conversion. The callback runs once for Ok and is skipped for
Err.

### `fold-result`

```lykn
(func (fold-result A E R)
  :args ((:Result :A :E) result
         (:function (:A) :R) on-ok
         (:function (:E) :R) on-err)
  :returns :R
  :body
  (match result
    ((Result:Ok value) (on-ok value))
    ((Result:Err error) (on-err error))))
```

Only the selected callback runs, exactly once; both callback results must
join at R. A number result in one arm and a string in the other falsifies the
single-R promise. Repair either arm to R or choose an explicit common result
type. A branch that always throws does not constrain R. Ordinary exceptions
from either callback propagate; they do not become Err.

## Worked pipeline and repairs

Use an expected Result type to close a constructor whose case supplies only
one argument:

```lykn
(bind (:Result :number :string) initial (Result:Ok 41))
(bind (:Result :number :string) incremented
  (and-then-result initial
    (fn (:number value)
      (Result:Ok (+ value 1)))))
(bind (:Result :string :string) shown
  (map-result incremented
    (fn (:number value) (String value))))
(fold-result shown
  (fn (:string text) text)
  (fn (:string error) (template "error: " error)))
```

The first typed bind supplies the error type missing from `Result:Ok`. The
sequencing callback keeps E as `string`; mapping changes only the success
type; fold requires both handlers to return string. If the parse stage
instead returns `Result<number,ParseError>`, and-then cannot silently combine
it with `Result<number,ConfigError>`. First map the parse error explicitly
into ConfigError, then sequence. If the second fold callback returns a
number, the join rejects it at that branch; repair the callback or select a
different R.

For a whole `if` or `cond` result, gather only normally returning branches
before reporting unresolved parameters. A throwing branch contributes none.
Conflicting normal results are reported at the later source branch with the
earlier constraint noted. A branch that returns `Result:Ok 41` alone cannot
choose E; add a complete typed bind/return expectation or a normal Err branch
that establishes E. If no context resolves the parameter, diagnose rather
than inserting `:any`.

## Gradual, foreign, mutable, and runtime boundaries

1. **Explicit dynamic is authored.** A programmer-written `:any` input,
   result, or applied argument opts that position out of a concrete static
   relationship. A new `Option<any>` is not assignable from an existing
   `Option<number>` by widening; containers remain invariant. A foreign or
   otherwise unknown expression cannot force inference to `:any`. If the
   desired result is dynamic, spell `:any` at the appropriate boundary and
   accept that uses there lose the concrete payload guarantee.
2. **Foreign values are not owner evidence.** An imported JS object with a
   matching public `tag` has no proven Lykn owner or payload argument.
   Counterexample: a copied `Ok` object is accepted solely by tag, then
   reaches a typed helper. Repair at import with an explicit validator or a
   trusted versioned interface that preserves owner identity and generic
   relationships. The static and declaration rules for such imports are S04
   work.
3. **Owner and payload facts are separate.** A constructor token or a checked
   match can prove family/case membership under the existing rules. It does
   not prove that a writable payload remains of its declared type. A
   foreign write through an alias falsifies the payload guarantee while the
   owner token remains; revalidate before using the payload as A/E. A fresh
   validation establishes facts only for the value it checked, not stale
   aliases.
4. **Aliasing invalidates conservatively.** Passing a typed value to an
   unknown mutator, storing it in a writable object/array, or capturing it in
   an escaping callable invalidates affected facts according to Arc10's
   existing escape/storage rules. A direct payload write invalidates that
   payload fact. A callback's signature is not an effect summary: even when
   it does not receive a container argument, it may capture another alias
   and mutate that container. If a function calls such a callback and then
   returns the pre-existing container, its old payload fact cannot be
   restored merely from the callback's input/output types. The counterexample
   is continuing to read `number` after a callback writes a string through a
   captured alias. Repair by making the value immutable at the boundary,
   copying/reconstructing it, or validating on re-entry. Exact effect rules
   stay with Project03 / TC-04 recipients.
5. **Checked and stripped differ at runtime only.** Static body checking and
   generic substitution must run in both modes. Checked native output may
   insert runtime assertions at supported boundaries. Stripped output removes
   those assertions, so it cannot revalidate an alias at runtime. A payload
   fact justified only by an emitted runtime guard cannot be advertised as an
   unconditional stripped-runtime guarantee; static substitution does not
   reify abstract A. Public Source must enforce the same static contract; it
   currently has no native assertion-stripping switch. A runtime owner token
   never records A/E.
6. **Declarations preserve promises.** A generated declaration that erases
   a generic relationship to `unknown` or bare `Function` falsifies an
   exported generic API. Future trusted declarations must preserve the
   quantifier, input/output relation and owner identity. Untyped JS imports
   remain unknown unless the consumer explicitly validates them.

## Current evidence versus proposal

### Operational limits for the first implementation

Use equality for the first set of concrete types. The variance directions
above document how to test a future proven subtype relation. They introduce
no widening, new hierarchy or automatic union. A deliberately dynamic
argument may select a dynamic instance only when the position is explicitly
dynamic. Passing an unknown value into `identity` cannot prove an expected
`:number`. Require a value check and a stable snapshot first. Even an
explicit `:any` result from foreign code cannot discharge a rigid A in a
generic definition. A dynamic consumer may receive a fully typed value
without solving any holes in the value's construction.

Solve a call locally before its result escapes. Gather known constraints
from the expected result and each argument, push available input types into
callbacks, check their bodies and repeat until no new information appears.
Reject cycles such as A = Option of A. A bare callback annotation never
licenses assuming that its body returns the desired B. Reject unresolved
slots at this boundary even when a later use might constrain them.
For example, `(map-result (Result:Ok 1) (fn (:number n) (String n)))`
solves A and B but lacks E. Expecting `(:Result :string :FileError)`
supplies E. Expecting `(:Result :number :FileError)` instead conflicts
with B. The expected type does not change the runtime evaluation order.

Evaluate the callee and arguments in order. Later arguments can mutate
earlier ones. Recheck live facts on entry and on every normal continuation
after an opaque call. In `(consume box (touch box))` the first expression
has already selected the object when the second one writes its field.
Kill facts for reachable writable paths including captures. With no safe
bound on reachability, drop all potentially shared mutable facts. A fresh
outer wrapper does not restore a nested object shared with a writer.
A primitive snapshot taken before a call survives. Require revalidation
of changed paths or reconstruction from validated snapshots before a
concrete projection. A writable `Box<number>` viewed as `Box<any>`
permits a string write through the wider alias. Reject both directions.

These are static obligations in both modes. Explicit validation that
survives stripping, paired with trusted production or fresh construction,
can support a static fact. An erased guard cannot. Continue to require
an explicit fallback for an open JS subject. A TypeScript declaration
cannot authenticate a producer. Preserve one token per evaluated owner
and a shared nullary singleton across erased instances.

### Baseline

At the S01 release pin, native and strict Public compilation accept an
uncalled function whose declared return type conflicts with its body. A
checked call raises a return TypeError; stripped native output returns the
wrong value. A callback mismatch can compile and fail only when the callback
is called. Wrong arity is rejected before execution. The `:function`
annotation checks callability but not its input/output relationship. S01's
foreign-mutation control writes a string into a payload originally
constructed from a number: the owner/tag survive, the payload changes, and
checked re-entry catches it while stripped output reads the changed value.
The current exported helper declaration collapses its `:any` result to
`unknown`; no generic interface relation is preserved. See [S01's current
types](../../slice01-current-types-and-consumer-witnesses/artifacts/current-types.md)
and [Arc10 mutation/escape evidence](../../../../project03-language-evolution/arc10-adt-subject-evidence/slice05-mutation-and-escape/closing-report.md).

The current release also rejects the proposed `(func (f A) ...)` head in the
Public compiler and panics in the native binder before returning a source
diagnostic, even when its result annotation is a primitive. This is a
syntax-acceptance defect in the proposed surface, not evidence that its
generic relationship is implemented. Receiving compiler work must make the
accepted grammar parse safely and diagnose malformed declarations; see
[the release-control receipt](release-controls.md).

The proposed abstract-body rejection, fresh instantiation, generic callback
relations, exact error compatibility and declaration preservation are not
current release behavior. The receiving implementation slices must test
them in both compilers and in checked/stripped output. This document does not
authorize implementation or claim compiler verification.
