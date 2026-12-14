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

## Final independent feature disposition

The independent Luna 6/high reviewer accepted
`28e5a22b0a91a69957d54d9fbbb1b209af76f8bf` in a fresh private
checkout. Its parent is `3cc670e35edf0d1c42ddb93477f0af65d1ccd22c`.
The final delta is the public JS role walk, its byte-identical
embedded copy, and the strict scalar-let diagnostic test. The
original lax whole-and-destructure and marked-kernel transport
tests passed on this revision without changing their assertions.

CC, CDC and the independent reviewer all ran real `make check`
with exit zero. The CDC run passed dependencies, citations, release
build, Clippy, formatting, syntax/lint, Rust tests, 1,673 corpus
tests with 75 steps, and 484 documentation tests. The independent
reviewer repeated the three affected suites and scoped-let suite
with 86 passed and no failures, and reproduced the native closure,
order, array/object, empty-scope, macro-default, control-transfer
and raw/escaped kernel runs. CDC repeated 16 native programs with
byte-exact stdout, three identical compiler rejection diagnostics,
and the public JS empty-scope and value output. The independent
reviewer reported no remaining feature finding at this exact pin.

The worktree is clean and its five commits from the original base
are linear. The final two commits parse both co-author trailers.
The initial implementation, strict-test follow-up, and scope-role
correction contain both attribution lines with a blank between them.
Git parses only the final line as part of the trailer block. This
metadata requirement remains open under SC-05. It is independent
of the accepted source and runtime behavior and requires explicit
authority to rewrite those existing commits.

The release branch advanced from `0ad98903` to `7c61da5c` while
the task was in progress. This acceptance applies to the original
task base and exact candidate. Integration needs its own exact
revision and checks. The nested `lykn check` distinction noted
above remains visible. Source-wide examples and book changes remain
with the next increments.

## Local trailer repair and close

On 2026-12-14 the Operator approved rewording the first three local
commits. Git now parses both contiguous co-author trailers in all
five commits. The five author names, emails, dates and ordered tree
IDs match. Of the three messages selected for rewording, the first
two already had contiguous trailers. Only the third message changed
text, losing the blank line between its trailers. The other four
messages are byte-identical. The range remains linear, and the
whole-tree diff is empty. The independent reviewer reproduced the
comparison using raw Git commit objects. Prior runtime and package
verification covers the identical accepted source.

| Original | Reworded descendant | Identical tree |
| --- | --- | --- |
| `15196ca115aa1700f9b4ddc9e3490f83b8322d81` | `5fc7f755fa59a5037872be3843fa5a7f4181637d` | `859ac5c13be56f670c6136e19dfb4b8c16edfc0b` |
| `0065d26f5e359cbb401d917534eb134896ff5b20` | `c726a8a6d74442d6b314b1f57041f77923e58fe5` | `c3a29065dbc332f4f00ce24ed48f981056dcc714` |
| `634e41263056528994c99130ba1a1ef94c162acf` | `17642c92b293cc7b2a2d15a1fed62a16da1318a1` | `f152d1dc677f9e59d662293f211ec5c7cde0c718` |
| `3cc670e35edf0d1c42ddb93477f0af65d1ccd22c` | `bedb40d7b767bf558df76db544f973634a103b61` | `d68b63033abed3fa5270aaab23c95b45080ee8be` |
| `28e5a22b0a91a69957d54d9fbbb1b209af76f8bf` | `b04652364e570cc1ca846c5f52fccae36e24caf6` | `310866bf0598cb166d6ac20d31b006d1768dd2fc` |

The recoverable old tip is `backup/scoped-let-pre-trailer-reword-28e5a22b`.
The closed Slice 01 pin is `b04652364e570cc1ca846c5f52fccae36e24caf6`
on `codex/scoped-let`.
