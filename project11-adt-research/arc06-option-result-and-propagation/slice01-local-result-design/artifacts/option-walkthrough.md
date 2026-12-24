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

## Next lesson

The UI always needs text, even when the count is absent. Begin with an
explicit match returning a string, then introduce `option:fold`. Give the
Some handler one argument and the None handler zero. Later revisit the
same example with Result when the caller needs a reason for failure.

## Review notes

Duncan endorsed the presence/nullish distinction, constructor and match
syntax, value-first threading, type/module casing and `and-then` in the
walkthrough. The [remaining decisions](contract.md) stay open. Before
publication, replace the sketches with runnable, checked package examples
and verify all four inputs, including skipped callbacks.
