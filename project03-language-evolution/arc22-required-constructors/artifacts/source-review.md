# Arc22 source review with Duncan

On 2026-12-26 Duncan chose to keep type-first fields. We compared a
bare parameter, an optional value and a result containing that optional
value. Seeing the annotation grow one layer at a time helped. Break the
constructor across lines when the field type is difficult to scan.

```lykn
(type (Response A)
  :constructors
  ((Reply
     (:Result (:Option :A) :string) answer)))
```

The native S02 compiler accepted this layout with Option and Result
declared and preserved it under formatting. Grouping a field as
`(answer Type)` changed the syntax. Duncan chose consistency with
function parameters. Teach the type-first progression in S04.

Duncan also approved distinguishing data literals in structural list
positions. Preserve explicit names, even array and object. Resolve this
generally in [S02b](../slice02b-reader-intent/slice-plan.md) before S03.
