# Why `and-then`? Following a retry count through Option

Teaching outline for the Book and guides. Show one step at a time.
Invite a prediction before revealing each result. The examples sketch
the [proposed API](contract.md). The [private controls](helpers.lykn)
use local names. These snippets assume the proposed imports and some
application functions. They are not standalone programs.

## 1. Is zero missing?

Start with `{"retries": 0}`. Zero means the caller explicitly disabled
retries. Compare it with `{}` and `{"retries": null}`.

```lisp
(bind retries
  (if (Object:has-own config "retries")
    (Option:Some config:retries)
    Option:None))
```

The three answers are `(Option:Some 0)`, `Option:None` and
`(Option:Some null)`. The field can be present and still need validation.
Use `option:from-nullish` only when the application deliberately treats
null and undefined as absence. It keeps zero, false and empty text.

## 2. How many attempts does zero retries buy?

From here on, assume the decoder has validated any supplied retry count.
Define `inc` as the application's add-one function. Count the initial
connection attempt too. Start with the explicit match, then name the
repeated operation.

```lisp
(match retries
  ((Option:Some n) (Option:Some (inc n)))
  (Option:None Option:None))

(option:map retries inc)
```

Zero retries gives one attempt. With no retry count, `inc` never runs.
Point out the type name in `Option:Some` and the module name in
`option:map`. Because the value comes first, `(-> retries (option:map inc))`
reads in the order the work happens.

## 3. What if the next function already returns an Option?

Move the setting under `network`. Either the section or its retry count
may be absent. Introduce two application functions in type notation.

```text
get-network  : Config  → Option<Network>
get-retries  : Network → Option<Number>
```

Try the obvious composition first. Ask what the type of the answer is.

```lisp
(-> config
    (get-network)
    (option:map get-retries))
```

```text
Config  →  Option<Network>  →  Option<Option<Number>>
```

Inside the Some branch, `map` wraps whatever the callback returns.
The callback already wrapped the retry count. For three retries we
therefore get `(Option:Some (Option:Some 3))`.

**Pause on the middle row.** Can we tell an absent network section
from an empty one? Should the connection code care?

| Input | With map | With and-then |
| --- | --- | --- |
| `{}` | `None` | `None` |
| `{"network": {}}` | `Some(None)` | `None` |
| `{"network": {"retries": 0}}` | `Some(Some(0))` | `Some(0)` |
| `{"network": {"retries": 3}}` | `Some(Some(3))` | `Some(3)` |

The table uses abbreviated values. A configuration editor might want
both layers so it can decide whether to create a section. A connection
manager may only need to know whether a count is available. For that
question, let the callback supply the entire answer.

```lisp
(-> config
    (get-network)
    (option:and-then get-retries))
```

Reveal the two Some arms side by side. Both operations skip the
callback on None.

```lisp
;; map       A → B
((Option:Some value) (Option:Some (transform value)))

;; and-then  A → Option<B>
((Option:Some value) (next value))
```

## 4. Read the whole computation aloud

```lisp
(bind attempts
  (-> config
      (get-network)
      (option:and-then get-retries)
      (option:map inc)))
```

Ask which calls run for each row. Missing network skips both
`get-retries` and `inc`. Empty network skips only `inc`. Zero retries
still buys one attempt.

**Naming sidebar.** Readers may know this operation as `and_then` in
Rust, `andThen` in Elm, `flatMap` in Scala or Swift, or monadic bind.
Lykn already uses `bind` to introduce a name. Introduce the terminology
after readers have seen why a second wrapper changes the answer.

## 5. How do we get a single answer out of an Option?

The settings screen needs a line of text even when the user never
configured retries. Start with the `attempts` value from step 4.

```lisp
(match attempts
  ((Option:Some n) (template "Attempt limit of " n))
  (Option:None "Using system defaults"))
```

Turn each arm into a function. Which one needs an argument? Why?

```lisp
(option:fold attempts
  (fn (:number n) (template "Attempt limit of " n))
  (fn () "Using system defaults"))
```

Some carries a number. None carries nothing, so its handler takes no
arguments. Both handlers return text. Exactly one runs. With zero
retries, the screen says “Attempt limit of 1”. With no retry count, it
says “Using system defaults”.

Now name those two functions and read the complete pipeline aloud.

```lisp
(bind description
  (-> config
      (get-network)
      (option:and-then get-retries)
      (option:map inc)
      (option:fold describe-attempts describe-defaults)))
```

## 6. What are we folding?

Put the type definition beside the proposed library implementation.

```lisp
(type (Option A) (Some :A value) None)

(func (fold A B)
  :args ((:Option :A) opt
         (:function (:A) :B) on-some
         (:function () :B) on-none)
  :returns :B
  :body
  (match opt
    ((Option:Some value) (on-some value))
    (Option:None (on-none))))
```

Imagine replacing each constructor with a function that tells us what
that case means on the settings screen. Each function takes exactly
the fields its constructor held. Both produce an answer of type B.

This is the **catamorphism** for Option. The shape of the data tells us
the shape of its fold. Readers who know a list fold may be looking for
the recursive step. Option has no recursive field, so a single case
selection finishes the job. For a tree, each recursive child would first
be folded into an answer for the parent to use.

## 7. Can we recover map and and-then from fold?

Ask readers to choose an answer type B for the fold. What if that answer
is itself an Option? Use these sketches inside the generic helpers from
the earlier lessons, where A is the input payload type.

```lisp
;; map — transform produces a plain value
(option:fold opt
  (fn (:A value) (Option:Some (transform value)))
  (fn () Option:None))

;; and-then — next already produces the desired Option
(option:fold opt
  next
  (fn () Option:None))
```

Trace `(Option:Some 0)` and `Option:None` through map with `inc`.
For and-then, let `next` be `get-retries` and return to the empty
network section in step 3. If we wrap the answer from `next` in
Some again, what happens when `next` returns None? We recover exactly
the `Some(None)` that the connection manager wanted to collapse.

These equations explain the API. The implementation can still use
direct matches. Later, ask readers to derive `result:fold` from Ok and
Err. Unlike None, Err carries a payload, so its handler takes an argument.

## 8. When does the default run?

Our connection manager allows three retries when the setting is absent.
Start with a fold that keeps the configured number. Then give that
common operation a name.

```lisp
(option:fold retries (fn (:number n) n) (fn () 3))
(option:unwrap-or retries 3)
```

With a literal, the timing is easy to overlook. Imagine a function that
reads the system retry count from disk. If the user set zero retries,
which of these lines touches the disk?

```lisp
(option:unwrap-or retries (load-system-retries))
(option:unwrap-or-else retries load-system-retries)
```

The parentheses around `load-system-retries` make the difference. The
first call passes a number, so the read happens before `unwrap-or` runs.
The second passes a function. `unwrap-or-else` calls it only on None.
With Some(0) both return zero if the read succeeds. If the read throws,
only the second expression can still return the configured zero.

Ask readers to recover the lazy version using the fold from step 7.

```lisp
(option:fold retries (fn (:number n) n) load-system-retries)
```

Both helpers belong in the initial Option API. For the next lesson,
try `{"retries": -1}`. Should a supplied but invalid value silently
select the default? Introduce Result to carry the reason for rejection.

## 9. Who owns a retry error?

Assume the decoder already checked that the field holds an integer.
For this example only, the retry policy allows zero through ten.
The same validator should work in a configuration reader and a CLI.
Which of these types should it have to know about?

```lisp
(type RetryError
  (NegativeRetries :number value)
  (ExcessiveRetries :number value :number maximum))

(type ConfigError
  (MissingField :string path)
  (InvalidType :string path :string expected)
  (InvalidRetries :RetryError reason))
```

Keep the validator concerned with retry policy. Let the configuration
reader supply the context. Show the proposed type transition first.

```text
validate-retries              Number → Result<Number, RetryError>
ConfigError:InvalidRetries    RetryError → ConfigError
after map-error               Result<Number, ConfigError>
```

Write the callback in full, then notice that the constructor already
has exactly the shape we need.

```lisp
(result:map-error checked
  (fn (:RetryError reason) (ConfigError:InvalidRetries reason)))

(result:map-error checked ConfigError:InvalidRetries)
```

Read the proposed pipeline aloud.

```lisp
(-> n
    (validate-retries)
    (result:map-error ConfigError:InvalidRetries))
```

Zero stays Ok and skips the callback. For twelve, follow the value and
maximum all the way to the reporting code.

```lisp
(Result:Err
  (ConfigError:InvalidRetries
    (RetryError:ExcessiveRetries 12 10)))
```

In step 3 we wanted to collapse two ways of saying “absent”. Here each
layer answers a different question. Did the operation succeed? Which
setting failed? What rule did it break? Keep all three answers until the
application decides how to display them.

### Author check before publication

On release/0.6.x at c69dbae3, the [local control](retry-example/retries.lykn)
uses a concrete Result with an open error slot and a local map-error.
Native checked and stripped runs produced [identical output](retry-example/observed.txt)
for 0, −1 and 12. This demonstrates constructor passing and payload
preservation. It does not establish the proposed generic signature.

The [generic pipeline](retry-example/original.lykn) failed native compilation
with [callable and inference diagnostics](retry-example/original.txt).
[Typed bindings](retry-example/typed.lykn) and a [lambda variant](retry-example/lambda.lykn)
also failed with [payload and callback diagnostics](retry-example/typed.txt)
and [related inference errors](retry-example/lambda.txt). Recheck against
the real optional package before teaching the compact form as runnable.

## 10. Two ways to map a Result

Return to the settings screen. It needs a label for a valid retry count.
If validation failed, the configuration reader still needs the complete
error. Give each job to a function.

```lisp
(func describe-retries
  :args (:number n)
  :returns :string
  :body (template "Configured retries = " n))

(-> checked
    (result:map describe-retries)
    (result:map-error ConfigError:InvalidRetries))
```

Here `checked` is the answer from `validate-retries`. Ask which function
runs for zero, then for twelve. Trace the two paths before naming the
pattern.

| Input | Callback invoked | Output in abbreviated notation |
| --- | --- | --- |
| `Ok(0)` | `describe-retries` | `Ok("Configured retries = 0")` |
| `Err(ExcessiveRetries(12, 10))` | `ConfigError:InvalidRetries` | `Err(InvalidRetries(ExcessiveRetries(12, 10)))` |

**Both type parameters change, yet only one callback runs for any
given value.** Draw both routes through the same square.

```text
Result<Number, RetryError>  ──── map ────▶  Result<String, RetryError>
           │                                           │
       map-error                                   map-error
           │                                           │
           ▼                                           ▼
Result<Number, ConfigError> ──── map ────▶  Result<String, ConfigError>
```

Try swapping the two calls. An Ok travels through the error mapping
untouched. An Err travels through the success mapping untouched. With
pure, total callbacks, both routes yield the same case and payload.

### Mathematical sidebar · A bifunctor

For functions `f : A → B` and `g : E → F`, the two maps together give
us a function `Result<A, E> → Result<B, F>`. This is the **bifunctor**
structure of Result. The mathematical name for the combined operation
is often `bimap`. We can express it with the two proposed helpers.

Invite readers to check two laws in addition to the square. Mapping
the identity function on each side preserves the value. Mapping twice
on each side gives the same answer as first composing the functions
on each side and then mapping once. Compare cases and payloads without
assuming that a wrapper object is reused.

**Connect back to fold.** Ask readers to rebuild the same transformation
with `result:fold`. This time the common answer type is itself a Result.

```lisp
(result:fold checked
  (fn (:number n) (Result:Ok (describe-retries n)))
  (fn (:RetryError reason)
    (Result:Err (ConfigError:InvalidRetries reason))))
```

For the next lesson, replace the label formatter with a function that
can itself fail. What does `map` do to an answer already wrapped in
Result? Which error type should the two stages agree on?

## Review notes

Duncan endorsed the presence/nullish distinction, constructor and match
syntax, value-first threading, type/module casing and `and-then` in the
walkthrough. He also requested the fold examples and the catamorphism
discussion for the Book. He endorsed passing the error constructor
directly and requested the bifunctor sidebar. The term `bimap` is
teaching vocabulary here. The [remaining decisions](contract.md) stay open. Before
publication, replace the sketches with runnable, checked package examples
and verify all four inputs, including skipped callbacks.
