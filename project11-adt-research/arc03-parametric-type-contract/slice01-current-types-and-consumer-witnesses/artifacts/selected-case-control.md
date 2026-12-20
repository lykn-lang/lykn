# A successful match can hide missing coverage

2026-12-19 · Release `746202ca` · Deno 2.9.6

Take the incomplete alias match over `Choice`. Selecting `Alpha(17)`
makes the only arm succeed, so executing that program alone cannot
distinguish a compiler that checked coverage from one that accepted a
partial match. In the [paired input](missing-at-runtime.lykn), select the
zero-field case `Choice:Beta` and keep the same alias and lone Alpha arm.

| Route | Selected Alpha | Selected Beta |
| --- | --- | --- |
| Native check and compile, checked and stripped emission | Reject missing Beta | Reject missing Beta at 4:1 |
| Strict Public Source, then Deno | Compiles and runs | Compiles, then throws `Error: match: no matching pattern` |

The arbiter ran the Beta control independently of the CC matrix. The CDC
repeated it on the release. Run `lykn check`, `lykn compile` and
`lykn compile --strip-assertions` on the input. In the built release
workspace pass its original text to `lykn(source)` from `lang/mod.js`
with default strictness and execute the emitted module in Deno. The native
diagnostic is independent of the selected case. The Public failure depends
on the input reaching an uncovered case.

Keep this pair for [Public coverage work](../../../artifacts/implementation-sequence.md)
and S02–03. The type contract must distinguish evidence for a closed owner
from the implementation of a coverage check. A generic payload parameter
alone settles neither the route nor the diagnostic phase.

## Does a top-level rejection prove the compiler follows an alias?

No. Keep the call and arm fixed and vary only the subject in the following
three programs. Each would select Alpha and print 17 if allowed to run.

| Subject inside the call | Native check and both compile modes | Strict Public followed by Deno |
| --- | --- | --- |
| [Fresh fielded constructor](nested-direct.lykn) | Reject missing Beta at 2:14 | Prints 17 |
| [One immutable binding](nested-bound.lykn) | Accept, both outputs print 17 | Prints 17 |
| [Second binding](nested-alias.lykn) | Accept, both outputs print 17 | Prints 17 |

This agrees with [Slice 25's bounded proof](../../../../project03-language-evolution/arc01-compiler-semantic-integrity/slice25-native-closed-match-coverage/slice-plan.md#one-delivery-two-ordered-gates).
An unproved top-level subject still receives the older pattern-based
diagnostic. That rule does not extend to nested arguments. The fresh
constructor control shows that the compiler visits the argument. Neither
the immutable binding nor its alias is certified by that proof. Require a
separate rule for carrying evidence across bindings, calls and mutation
before relying on it for a generic helper's result.
