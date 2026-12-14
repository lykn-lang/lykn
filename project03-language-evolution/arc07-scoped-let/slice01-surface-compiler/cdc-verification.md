# Scoped let compiler review evidence

## Exact baseline

At `0ad9890341de5350f9da662a52d8a9bd0f91ac70`, CDC's real
`make check` exited zero in a detached checkout with Deno 2.9.6.
It passed Rust, build, lint and citations, 1,660 corpus tests with
75 steps, and 482 documentation tests. Native baseline programs
confirmed control transfers and async expressions with `do`, and
showed existing patterned kernel `let` and `for` returning their
expected output. The exact native CLI was rebuilt with
`cargo build -p lykn-cli --bin lykn`. The similarly named umbrella
library package does not update that executable.

## Initial candidate and follow-up

The exact `15196ca115aa1700f9b4ddc9e3490f83b8322d81` candidate
diff, linear history and five public-to-embedded JS mirrors passed
inspection. Both the implementer and independent Luna/high reviewer
ran the focused public JS tests with 8/8 passing. CDC and the
reviewer used real native and public compiler and runtime surfaces.
Positive witnesses covered sequential shadowing, closure capture,
colliding emitted names, an earlier binding read in a default,
early function return and loop transfers, and ordinary kernel escape.

The initial full `make check` exited 2 at the old strict scalar
kernel-assertion test in the CLI Rust binary, after 232 tests in that
binary passed. The desired diagnostic now names the kernel escape
and new surface spelling. The independent reviewer reproduced the
test failure after a scoped local approval. Two prior review-gate
runs exited 2 at syntax checking when runtime macro subprocess I/O
was restricted. They remain separate from the reproduced test
assertion failure. Test-only `0065d26f5e359cbb401d917534eb134896ff5b20`
updates the strict scalar assertion. The implementer's ensuing full
run reached Rust tests and found a second expectation concerning
malformed bare `let` on a lax classifier route. That run is also a
failure, pending the corrected pin.

| Finding | Reproduced observation | Disposition |
| --- | --- | --- |
| Surface versus raw role | Legal one-pair `array` and `object` names can take raw declaration dispatch. Real CLI and public compilation found a rejection or malformed JavaScript depending on placement. | Hold SC-01/02. [Iteration 03](cc-prompt-iteration03.md) |
| Zero-binding body | Public statements leaked a local, public value compilation raised an unknown-node error, and a native direct tail could emit duplicate lexical declarations. | Hold SC-01/02. [Iteration 04](cc-prompt-iteration04.md) |
| Raw declaration projection | Patterned `.lyk` declarations and patterned `.lykn` numeric loop initializers treated the RHS `array` as a lexical call. Exact baseline printed `42` and `0, 1`, respectively. The initial candidate raised `ReferenceError`. Explicit kernel escape and scalar loops still passed. | Hold SC-03. [Iteration 03](cc-prompt-iteration03.md), with exact raw probes in [iteration 05](cc-prompt-iteration05.md) |
| Default expansion | A macro inside a scoped destructuring default was left as an undefined runtime call in the actual public and native compilers. The ordinary native bind control on baseline printed `40`. | Hold SC-01. [Iteration 05](cc-prompt-iteration05.md) |

A separate observed boundary is that `lykn compile` rejects
malformed and incompatible typed literal `let` arguments, and
`lykn check` can report success for those expressions when nested
in a call. A malformed nested bind on the baseline also passes
`check`. It does reject nested reserved target names through its
existing dedicated validation. Preserve that distinction when
reporting diagnostic coverage.

The source release advanced separately to `78ffea1d` while this
slice stayed on its original `0ad98903` base. Any future integration
has its own exact source and validation decision.

## First corrected pin and lint result

The actual branch ref identifies the first corrected commit as
`634e41263056528994c99130ba1a1ef94c162acf`, parent `0065d26f`.
An incorrect full suffix in the implementer handoff was caught
before dispatching tests against a source object. Public and embedded
mirrors were byte-equal and the diff check passed.

CDC's exact-pin `make check` built the release CLI and reached
Clippy, where it exited 2 on `needless_range_loop` at
`crates/lykn-lang/src/expander/mod.rs:154`. This prevented subsequent
targets in that invocation. [Iteration 06](cc-prompt-iteration06.md)
covers the iterator correction. Runtime review remains assigned.

The independent CDC focused matrix at `634e4126` reproduced 16
native successes, all stdout exact, three compile rejection controls,
and the public JS empty-scope/body-value cases. A separate warm
`make test` hit a stale-build refusal during Rust integration.
CDC retained that scratch build directory and generated fresh
packages for the exact `3cc670e3` gate. The freshness refusal
did not recur on the fresh build. Clippy, formatting, syntax,
and Rust all passed. The Deno suite exited with 1,669 passed,
75 steps and three failures. The specific test names and next
correction are recorded in [iteration 07](cc-prompt-iteration07.md).
The three earlier source commits have both attribution lines in
their message bodies, separated by a blank line. Git parses only
the final line as a trailer. The new iterator commit parses both.
No commit history was rewritten.
