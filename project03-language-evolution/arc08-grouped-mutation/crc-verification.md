# Independent Arc08 composition

The assigned Luna/high reviewer independently reproduced the compiler,
formatter, source and Book specimens at their exact task pins and accepted
the final compiler correction and Book pair. See [compiler](slice01-compiler-parity/crc-verification.md),
[formatter](slice02-formatter/crc-verification.md), and
[final composition](slice03-examples-book/crc-verification.md).

The coordinator reproduced canonical `make check` on `edc81976` with
2,199 Rust tests, 1,776 Deno tests and 98 steps, and 489 source doctests.
The full compiler-backed Book suite passed 457/457 at `0cf05779`.
Canonical mdBook HTML and EPUB builds passed and the archive integrity
check succeeded. The native baseline and post-change renderer output
was byte-identical and observed matched in-app DOM. The representative
parser printed the intended heading, code block and blank line.

## Local release integration — 2026-12-17

Arc08 and Arc09 were integrated together into Lykn `release/0.6.x` and
Book `main`. The [joint integration record](../arc09-binding-discoverability/crc-verification.md#local-release-integration--2026-12-17)
records the exact revisions, patch comparison, and full rerun.
