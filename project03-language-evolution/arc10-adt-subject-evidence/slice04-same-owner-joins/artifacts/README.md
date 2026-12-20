# Four ways an effect changes a later match

The S03 compiler at `1cd0abf8` and Book at `ef72051` retain the paired
430 source checks and 979 extracted documentation outcomes. The optimized
comparison reproduced all 948 emitted modules. Only 76 diagnostic streams
changed order. No outcome changed.

Run [the branch probe](branch-effects.lykn) from this directory after
compilation with the real Lykn CLI. Its arguments are the CLI, absolute
Deno path, fresh output directory and phase (3 for the predecessor and
4 for the new rule). Give Deno only write permission for that output and
permission to invoke the two executables. The [12 observations](branches-before.tsv)
exercise four programs on native check, compile and stripped compilation
with actual execution on successful output.

| Program | What can reach the match | Required result |
| --- | --- | --- |
| [Two possible sources](effects.lykn) | Either x or y can have escaped through the selected value | Decline both proofs. The run prints 23 then 41. |
| [Exclusive alternatives](exclusive.lykn) | The escape is in the other branch | Report the missing sibling. |
| [Possible prior effect](conditional-effect.lykn) | An effectful path can continue | Keep the subject unproved. The chosen path prints 23. |
| [Abrupt exit](abrupt-effect.lykn) | The branch that escaped the value threw and cannot fall through | Report the missing sibling on the normal path. |

Independently, phase 4 of the [same-source runner](../../slice03-qualified-singletons/artifacts/combined.lykn)
produced [nine red observations](expected-red.tsv) on the S03 compiler.
The missing sibling was missed by all three native routes for direct if,
an aliased cond and an if with an explicitly throwing branch. The
[package baseline](package-before.tsv) runs both [the partial](partial.lykn)
and [the complete](complete.lykn) consumer with 23. Use the S02 package
driver with these two module inputs and missing case Fault.
