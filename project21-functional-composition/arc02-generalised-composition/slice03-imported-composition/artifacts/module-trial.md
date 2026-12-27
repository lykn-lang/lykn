# One operator import, three libraries

[Plan](../slice-plan.md) · [Checks](../ledger.md) · [Compiler contract](../../../../project03-language-evolution/arc21-lexical-composition/slice03-imported-owner-selection/artifacts/module-contract.md)

The test consumer knows which library supplies each type. It brings
each implementation into scope as an ordinary named import. Importing
one operator suffices to use it for any of the three owners.

Read [the consumer](three.lykn) with the definitions of
[Option](option.lykn), [Result](result.lykn), [Writer](writer.lykn)
and [the generic wrapper](steps.lykn). The [barrel](barrel.lykn)
renames both exports along with the wrapper. Compare the
[annotated composition](forward.lykn) and
[the shorter version](generic-saved.lykn).

```lykn
(import "@lykn/fp" (>>= >=>))
(import "./option.js" (Option and-then))
(import "./result.js" (Result (alias and-then resume)))
(import "./writer.js" (Writer (alias and-then record)))
(import "./steps.js" ((alias wrap option-step)))
```

The declarations share the same mapping text. Each library owns its
own semantics. The consumer uses different local names to avoid a
collision. The aliases carry no special meaning. Test those properties
by exchanging the local spellings of the real implementation and an
equally well typed alternative. In one consumer only the alternative
is present. In another both are present. The first must fail. The
second must use the actual implementation.

## What the examples prove

| Input | Observation required |
| --- | --- |
| Three independent defining modules | Early Result error, later Result error, a missing Option and two Writer calls with left-to-right notes |
| A second-slot payload | Change the successful value type while the first parameter stays fixed |
| An imported generic wrapper | Specialise from an application and compose with another checked stage |
| Renamed re-exports | The type, checked implementation and unary step each survive forwarding and a second rename |
| Stage expressions with effects | Capture A then B once. Call f twice, g only on success. Observe ABffg |
| An ordinary shift and a shadowed name | Preserve ordinary arithmetic when no operator binding applies and honour a nearer function |
| Unused operator imports | Compare emitted JavaScript byte for byte against the source without the operator import, with and without an explicit implementation import |

Check errors at the right boundary. A failed producer does not count
as a rejected consumer. An unsupported standalone higher-order helper
is a separate producer check. Use two legal generic exports from the
same defining module for the stronger substitution test. Check
nominally distinct installations even with identical source. Include
a checked private helper in Writer and a deliberately invalid one as
a producer control.

This is a source-backed compiler trial. Project11 retains control of
the eventual packages and their public APIs. GC-04 owns the consumer
walkthrough and the Book section.
