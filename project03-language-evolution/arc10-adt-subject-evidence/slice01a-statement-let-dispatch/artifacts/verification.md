# What failed, and what the repair changes

On the [smallest complete program](../../slice01-evidence-model-and-census/artifacts/controls/active-choice.lykn),
Beta carries 29. Returning a different literal from each arm keeps the
experiment sensitive to wrong dispatch even when neither arm reads its
binding. The release ran successfully and printed `alpha`. The repaired
compiler prints `beta`. With a wildcard in the second position it prints
`fallback`. An unmatched partial match still throws.

## Cause

In native `crates/lykn-lang/src/analysis/lexical_owners.rs`, the top-level
form walker handed a classified statement `let` to `observe_surface_children`.
That visitor had no arm for the form. The expression visitor already knew
how to walk the raw scoped bindings. Missing lexical occurrences had three
observable effects.

1. If the only qualified use was inside the statement, the program could
   call an absent namespace.
2. With a separate qualified use, the namespace existed. Both patterns
   in the release output tested only for a non-null object after evaluating
   Choice. The first object arm won. Captured fields could be undefined.
3. A checked `:Choice` annotation on a scoped binding could let an
   unbranded JavaScript object through. The independent replay covers
   the same check through a namespace alias.

The new branch copies the outer environment, observes the annotation,
initializer and pattern defaults against the bindings already in scope,
then introduces each pattern and any owner alias. Body forms share the
resulting local scope. A common helper handles binding values and pattern
expressions for ordinary bindings, raw scoped bindings and classified
statement bindings. The adapters retain their respective path prefixes.
The raw route for nested expressions remains in place.

The regenerated match checks the owner token and case tag before reading
the payload. There is no new emitter, Public implementation, runtime brand,
or rule propagating family evidence through a value alias.

## Regressions and controls

- [Release](dispatch-before.tsv) and [candidate](dispatch-after.tsv).
  The same 14 inputs run through two native modes and strict Public.
  The release has 22 unexpected native outcomes. The candidate has zero
  unexpected outcomes over 42 runs. The guard evaluates the initializer
  once, the second default stays unevaluated and the outer namespace
  resolves again after the inner shadow. The test-only copy of the final
  CLI regression fails on release with an unbound `alpha` payload.
- [Diagnostic comparison](diagnostics.tsv). Ten inputs, two revisions
  and three native commands. All 60 outcomes match their oracles.
  Three statement forms now receive the same errors as their expression
  counterparts on all three commands. They have a wrong constructor
  argument count, a wrong pattern field count, or an immediately matched
  fielded constructor missing Stop. A named partial subject still passes
  the compile-time check. In the field-type control the emitted checked
  program throws `TypeError` for a string count. Stripped output retains
  the string, as expected.
- [Independent driver](tooling/replay-repair.lykn). The 23 inputs overlap
  the 14 above. Do not sum the matrices. In particular, a factory returning
  a plain object as `:any` exercises the runtime checks without first
  triggering the compiler's known-literal diagnostic. Direct and aliased
  checked bindings now reject it. Stripped bindings still accept it.

## Frozen migration delta

At compiler `4c39dd12` the [S01 population](../../slice01-evidence-model-and-census/artifacts/baseline/README.md)
gave the same 387 accepted and 43 rejected source units, plus 944 accepted
and 31 rejected documentation inputs. These include prior negatives.
All 975 extracted inputs and 944 successful documentation outputs agree
byte for byte. Diagnostic groups moved in 80 examples. A repeat run of
the unchanged release also reordered groups. No exit, message, location,
suggestion or multiplicity changed after normalizing scratch paths,
trailing stream whitespace and group order.

The isolated observer's [144 sites](../../slice01-evidence-model-and-census/artifacts/census/occurrences.tsv)
and [unit exceptions](../../slice01-evidence-model-and-census/artifacts/census/unit-exceptions.tsv)
compare byte for byte with the S01 files. The three getter-sensitive
matches in the semantic-role fixture preserve the complete output in
both modes. Field reads remain `outer.value`, `inner.value`, then
`wrong.inner.value`. Guide 00 block 46, the fourth qualified site,
still emits the same complete match on `a`. None of these comparisons
counts the Book addition or asserts that S02 will have no migrations.

The new §10.6 block is a separate example. Re-extraction with the paired
Book preserved every earlier block and added only that one compiler input.
The delivered exercise changes just the constructor while keeping the
parcel code fixed. See the [replay procedure](README.md).
