# Which end of the wire gets to decide?

Private Book `codex/p11-parametric-types-book` at
`bd3b0d728786535b0f26cb714dd58d54956226df`, parent `bcd896d`.
Chapter 10's `src/part2/chapter10/8da-what-stays-put.md` adds a
weather station, a calibration note and two helpers named `latest`.
Readers can distinguish an older writable library from a new producer,
an extra field from a shared sensor, and an exported constructor from
proof that a function always returns one of its cases. Future behavior
is labelled. The experiments continue to describe the real release.

Reused the [S03a reader and run instructions](../../slice03a-immutable-adt-defaults/artifacts/book-receipt.md)
and the [pinned driver](../../slice03a-immutable-adt-defaults/artifacts/controls.md#reproduction)
on release `c2fdff160fb5e300373de03630dc3b5181bb5b9a` with Deno 2.9.6.
The seven Chapter 10 pages yielded 55 Lisp blocks, nine runnable and
46 marked skips. The extracted programs matched their previous sources.
The 20-program replay across native checked, native stripped and Public
matched the [earlier observations](../../slice03a-immutable-adt-defaults/artifacts/observations.json)
byte for byte, including all 27 runnable Book executions. The changed
page's `lykn test --docs FILE --fence lisp` passed four with five skips.
The reader and driver emitted unused-binding warnings.

`make test-build` and `mdbook build` passed. Inspected the new passage
in HTML and the EPUB chapter. `unzip -tq` passed. The existing Mermaid
preprocessor reports mdBook 0.5.0 versus 0.5.4. The private lesson
does not demonstrate an implemented cross-module feature. The
[receiving plan](../../../../project03-language-evolution/artifacts/parametric-delivery.md)
assigns executable examples and diagnostics to their actual deliveries.
