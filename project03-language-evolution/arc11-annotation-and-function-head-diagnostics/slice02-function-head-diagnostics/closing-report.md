# Where the name belongs

2026-12-20. FH-01–04 accepted on the [private pair](../closing-report.md).
The [original fix](cc-return.md) requires an atom before offering a
name occurrence to the binder. The classifier can now locate the
wrong name without an internal panic.

The [first follow-up](cc-prompt-iteration01.md) caught declarations in
function bodies. Its [return](cc-return-iteration01.md) passed focused
tests, yet it mistook the name of a class method for a declaration.
The [second assignment](cc-prompt-iteration02.md) and
[repair](cc-return-iteration02.md) use the language's existing executable
positions. A method named `func` must print 42. A malformed definition
inside the method must fail. Both sides appear in the
[replay](../artifacts/replay.md) and [review](../cdc-verification.md).
The [Book](../artifacts/book.md) starts with a call and repairs its
definition by moving the parameter out of the name slot.
