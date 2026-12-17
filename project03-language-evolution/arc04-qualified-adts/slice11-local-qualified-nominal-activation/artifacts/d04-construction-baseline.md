# D04 construction baseline and runtime proof set

Native/public compiler parent `d7d7c61a771f7f92307a49c15ae1e2f4eb2f8b6f`;
paired Book parent `b69fa88367614121f6db2d9cefadd8fedfce6f7f`.
The native optimized binary copied from that candidate has SHA256
`6a1016e20413b1180a852ec372d7cab4aaedb98f2466d8b9108b3ef59d64e8a0`.
Root also copied the exact materialized public and browser build.
Deno 2.9.6 runs all emitted witnesses. Helper sources are Lykn.

Root compiled and ran both existing emitters for the new public
behavior targets. The [issued bridge](../cc-prompt-iteration04.md)
states the private Source scope. These are pre-implementation
observations, including actual failures.

| Actual witness | D03 observation | D04 success condition |
| --- | --- | --- |
| [Same-named private constructors](witnesses/d04-private-owner-construction.lykn) | Native check rejects the duplicate flat `Text`; public/browser emitted JS fails to parse with both flat functions. | All construction assertions and descriptor stdout from the [construction preflight](nominal-construction-preflight.md). |
| [Value-only activation](witnesses/d04-value-only.lykn) | Both emit; execution fails when evaluating the missing owner namespace. | `Available true true`, then `undefined undefined`. The alias, frozen namespace and singleton work without any direct case call or flat binding. |
| [Ordinary same-short name](witnesses/d04-flat-case-name-function.lykn) | Both emitted modules hit a JavaScript duplicate declaration. | `ordinary qualified`; the separate user function remains callable. |
| [Owner binding collision](witnesses/d04-owner-name-collision.lykn) | Both compile; execution accesses `Label` before initialization of the later unrelated binding. | Both strict compilers reject the conflicting declaration once the type becomes a runtime owner. |
| [Reserved tag](witnesses/d04-reserved-tag.lykn) | Both compile; execution is stopped by the missing namespace. | Both strict compilers reject using `tag` as an activated payload field. |
| [Host shadows and checked fields](witnesses/d04-host-shadow-and-checks.lykn) | Both compile; execution first hits `Symbol.Payload is not a function`. | Checked output prints `valid 11 true`, `checked TypeError`, and `user bindings false shadowed TypeError`. Stripping changes the second line to `unchecked eleven`. |
| [Alias evaluation](witnesses/d04-alias-tdz-proof.lykn) | The first guarded call prints an early `ReferenceError`, then evaluation fails at the missing namespace. | The qualified use sees the alias TDZ before consuming arguments, and succeeds later. See the independent runtime proof. |
| [Escaped use](witnesses/d04-escaped-only.lykn) | Both compile to the existing flat producer plus untouched raw member expression. | Both retain byte-identical output for the escaped-only source. |
| [Legacy flat construction](witnesses/d04-legacy-bare-construction.lykn) | Both execute and print `Text old source Missing`. | Same actual output and corresponding compiled bytes. |
| [Legacy exported constructor](witnesses/d04-legacy-inline-export.lykn) and [consumer](witnesses/d04-legacy-inline-consumer.lykn) | Both separately compiled consumers print `Text inline legacy`. | Same runtime, native companion declaration and corresponding emitted JS. |

The [independent readiness packet](d04-readiness-and-proofs.md)
adds real two-module loader identity and inherited descriptor pollution
tests. Both are required against actual candidate output. No portable
JavaScript is assembled by the proof helper. The
[kernel writer invocation](witnesses/d04-write-native-kernel.lykn)
consumes the actual native `--kernel-json` through `lang/compiler.js`.

The Chapter 10.2 draft supplies four output-bearing Book fences.
The real `lykn test --docs src/part2/chapter10/2-type.md --fence lisp`
generates four tests on D03 and fails all four with missing `Reading`
(the final block catches `ReferenceError` where it expects `TypeError`).
This shows that reading the Markdown or compiling the snippets is
insufficient evidence. Configured draft HTML and EPUB build, and the
EPUB integrity check passes. Root will retest final text with the
same accepted candidate and run the checked and stripped last fence
on native output.
