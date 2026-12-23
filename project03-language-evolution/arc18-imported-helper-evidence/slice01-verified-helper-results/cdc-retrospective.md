# What changed under review

A positive execution alone was a weak test. The first counter ran
correctly even when the native checker forgot what the call returned.
The decisive comparison used a typed receipt in both programs, changing
only the initializer from a direct constructor to the checked helper.
Binding its string field to a number failed for the constructor and
passed for the helper. With assertions enabled the latter threw. With
them stripped it printed `string`.

1. [Public correction](cc-prompt-iteration01.md) addressed the helper
   parameter discard, naming and lint checks. The earlier exploratory
   whole-expander lint also reported five pre-existing findings.
2. [Native correction](cc-prompt-iteration02.md) grouped borrowed graph
   inputs after Clippy rejected an eight-argument function. The initial
   authoring also caught a contextually typed `:any` argument and paths
   depending on removable formal checks, including `if` and `do`.
3. [Projection and scope](cc-prompt-iteration03.md) addressed the
   differential, mutation and lexical shadowing. The intermediate 03
   build fixed the small example. An inner binding with the same name
   could still erase the outer proof or confer it on unrelated matches.
   The reviewer varied only that scope. One stripped execution then
   printed `number` for a string. The paired programs are durable Rust
   regressions. An intermediate change also altered three existing
   diagnostics. Restricting the stale-field handling to the affected
   helper path restored all 62 existing parametric checks.

The review driver initially camelized data keys and a failed regeneration
left a stale profile. Only explicitly recompiled and rechecked profiles
count. Native authoring failures include the first malformed delimiter,
fixture binding shapes and absent Deno declaration redirects. An early
TypeScript client inferred JS. The replacement supplies explicit
`@deno-types` redirects and requires six rejected uses. The first
foreign replay used a reserved word as an alias. The retry named that
binding `public-compile`. These attempts remain distinct from product
failures. The intermediate Book run used the pre03b hashes. Later
working changes made the post-build 03b snapshot unsuitable for review.
Use the separately frozen final inputs in [verification](cdc-verification.md).

For the next rehearsal, keep each evidence test paired with a program
that changes only the source of trust. Keep the outer value live after
a nested binding goes out of scope.
