# Source review 4 · Explicit type evidence

On 2026-12-27 Duncan adopted this general Lykn language principle.

> A type is explicit when the written code determines it uniquely.
> Derive it from that evidence. Never guess.

Keep required annotations at boundaries. Within a checked expression the
author may omit redundant annotations. In programming language terminology
this is a restricted form of type inference. A default type, a runtime
observation or an arbitrary choice among alternatives cannot supply a
missing fact.

```clojure
(bind lookup-limit
  (fn (:string key)
    (if (= key "fast") (Option:Some 0) Option:None)))
```

The parameter supplies `:string`. The payload of `Some` fixes `T` to
`:number`. Both branches must agree, so the same type applies to `None`.
The local signature is `(:function (:string) (:Option :number))`.
A subsequent checked use can rely on it. The [lookup trial](constructor-values.md)
records the current compiler gaps. This is a design decision, with
[implementation and verification](compiler-intake.md) outstanding.

## Diagnostic requirement

When a required type cannot be determined uniquely, stop before emission.
Identify the relevant expression and unresolved parameter, show missing
or conflicting evidence and point to the smallest place the author can
supply or correct it. Distinguish conflicting types from absent evidence.
Stripping runtime checks must leave the static decision unchanged.

## Source review 5 · Open question about scope

Given `describe-limit` with signature `(:function (:number) (:Option :string))`,
should its input constrain `Option:None` inside the same call to `>>=`?
Should that evidence also travel backwards across a separate local binding?
The recommendation is to check the whole call together and settle each
local binding at its definition. Neither scope choice is adopted yet.

The [five controls](lookup-context.tar.gz) use group `inference-review02`
and the same observer as the [constructor trial](constructor-values.md)
at release `87359a59`. Checked native, stripped native, public and browser
each yield the following results.

| Input | Observation |
| --- | --- |
| `typed.lykn` | An explicit `(:Option :number)` binding executes and returns `None`. |
| `conflict.lykn` | An explicit `(:Option :string)` binding conflicts with the callback input. |
| `isolated.lykn` | An unannotated `None` binding lacks `Option.T`. |
| `bare.lykn` | A later call using that binding leaves the same error. |
| `inline.lykn` | `(>>= Option:None describe-limit)` is rejected. Native reports a directly checked bind restriction. Public and browser report a forbidden write despite no such write in the source. |

Packet SHA-256
`a5326ea42b51583bf8fbcba55198cca2bf5cfe7a1141ce13e7750efeebbe35c1`.
