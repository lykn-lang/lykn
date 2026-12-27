# S04 · What the examples establish

[Fresh author](guide-only-author-prompt.md) · [Retry](guide-only-retry-prompt.md)
· [Duncan’s review](../../artifacts/source-review.md)

The author chose Ticket, Pocket and Delivery from the skill and linked
guides. The grammar worked. The failed attempts matter because the
question a reader brings is usually “can I use this value?” A plain
Parcel with a numeric field could not serve as the payload in the
author's generic Pocket construction. Using plain Delivery and Parcel
worked. The lead separately checked complete annotations on both
bindings and an inline Box. See [D-2612-LBDG](../../../../backlog/discoveries.md#d-2612-lbdg--local-ordinary-adt-as-a-generic-payload)
for the control against release.

After the teaching update, the same author tried a new program with
nested generic types. The first attempt failed. The second used open
helper parameters and fallback clauses. It printed the three predicted
lines. The recordings under `a22-s04-cdc/guide-author` distinguish
first-pass authorship from the revised-guide trial.

## Lead follow-up with a typed parameter

This is a separate example derived from that trial after the author
finished. It keeps the parameter type and matches all three alternatives.
The successful source is `a22-s04-lead/signal-final.lykn`.

```lykn
(type (Sample T) :constructors ((Measured :T reading) Missing))
(type (Signal T) :constructors ((Received (:Sample :T) sample) Silent))

(func describe :args ((:Signal :number) signal) :body
  (match signal
    ((Signal:Received (Sample:Measured n)) (template "Reading " n))
    ((Signal:Received Sample:Missing) "Missing")
    (Signal:Silent "Silent")))

(bind (:Signal :number) received (Signal:Received (Sample:Measured 23)))
(console:log (describe received))
(bind (:Signal :number) missing (Signal:Received Sample:Missing))
(console:log (describe missing))
(bind (:Signal :number) silent Signal:Silent)
(console:log (describe silent))
```

Both checking and execution succeeded. Output was `Reading 23`,
`Missing`, then `Silent`. With all three bindings before the first
log, the checker reported missing construction evidence at 13:24 and
14:24 on release and candidate. Compare `old-signal-function.lykn` and
`signal-function.lykn`. Moving the last two bindings next to their calls
made the fallback unreachable in `signal-staged.lykn`. Removing it gave
the example above. Direct nested matches in `signal-typed.lykn` also
passed. This observation concerns evidence across calls. It establishes
no new typing rule.

Replay from the compiler root with `target/release/lykn check FILE`
and `target/release/lykn run FILE` on passing cases. Use ac262de0 for
files prefixed `old-`. The first-author files have their own instructions.
The lead controls are independent of the author’s outcome.
