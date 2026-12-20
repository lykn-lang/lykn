# The same singleton, two different owners

The [identity example](identity.lykn) reads the same case through a local
namespace alias, names it a second time and compares a same-spelled case
on another owner. On the corrected S02 compiler in both ordinary and
stripped mode, the real Deno output is

```text
true true true false
same owner
different owner
```

The four observations on line one are the frozen namespace, the frozen
instance, the same identity via an alias and a distinct other-owner case.
The final two lines check actual pattern selection. A zero-argument call
is a different operation and remains invalid. See D-2612-MIXZ for the
separate mixed-layout risk.

## Entry census

The paired `c63d5f8b` and `2070462c` comparison retained all 430 source
outcomes and 978 documentation outcomes, with all 947 previously emitted
modules unchanged. The S01 member-atom review identifies four qualified
singleton matches, one complete Option match in test/surface/type_test.lykn
and three matches with fallbacks in test/fixtures/semantic-roles/adt-pattern-correctness.lykn.
Check the whole population, including existing rejects.

The [same-source probe](combined.lykn) starts with the same arguments as
the [S02 route runner](../../slice02-immutable-local-bindings/artifacts/README.md).
Pass phase 2 for this baseline, 3 for the new native rule, 4 and 5 for
the later native increments and 6 for Public parity. The [phase 2 receipt](before.tsv)
contains 151 successful checks across 17 programs. Phase 3 on the same
input compiler has [nine failing expectations](expected-red.tsv). All
three native routes accept a partial direct value, a transitive alias
and an omitted selected case. Only the last can be detected by running it.

Use the [package runner](../../slice02-immutable-local-bindings/artifacts/package/package-gate.lykn)
and layout from S02 with this directory's [partial](partial.lykn) and
[complete](complete.lykn) inputs and missing case Fault. The [predecessor
build and clean stage](package-before.tsv) accept both. Both separate
consumers print `value 23` despite the missing sibling in the first.
