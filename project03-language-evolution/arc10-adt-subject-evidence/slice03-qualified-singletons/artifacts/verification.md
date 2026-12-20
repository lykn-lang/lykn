# S03 migration and behavior

The [old and new programs](README.md) establish the identity of a local
singleton. A resolved zero-field case now carries its actual local owner.
The program must handle that owner's siblings even if the current subject
is known to be the empty case. Calling it as a function still fails.
Reading a fielded constructor without calling it still gives a function.

The occurrence marker identifies a source use. The resolved case identifies
the singleton. Those are distinct. Two reads through different names for
the same namespace refer to one object. Once one name escapes, the existing
aliases lose their proofs. A fresh read can establish a new proof. A later
escape even through the old name affects that same singleton again. Compare
the [shared example](shared.lykn), where only the last match fails at 7:14,
and [the independent controls](independent/replay-singletons.lykn).

## Reproduced at 1cd0abf8 and ef72051

- The prospective compiler and frozen compiler both retained 430 source
  outcomes and 978 documentation outcomes. All 947 emitted JavaScript
  files were identical. The final comparison found 81 streams with
  reordered diagnostics and no other differences. All four member
  occurrences in the preflight stayed valid.
- On the [updated corpus](paired-delta.json) one §10.7 example was added.
  All 978 earlier examples remained. The optimized compiler comparison
  reproduced all 430 + 979 outcomes and 948 emitted files. The only
  differences were 76 reordered diagnostic streams.
- The [17-case probe](after.tsv) gave 145 successful compile/runtime
  observations. All three native positions for each of the three
  partial fixtures now fail before execution. The [package](package-after.tsv)
  independently rejects the missing Fault at 5:5 in build and clean dist.
  Only the complete consumer runs and prints `value 23`.
- Both real package layouts had byte-identical 80-observation S02 and
  145-observation S03 results. The S02 expansion regression passed all
  21 controls. The staged htmx module passed Deno check. The full
  `make check` passed, including the actual macro-export fixture,
  1,818 language tests with 121 steps and 491 documentation tests.
- The updated [reader example](reader/fixtures/complete-singleton.lykn)
  matches both subjects *before* calling inspection functions. Its
  [negative](reader/fixtures/partial-singleton.lykn) uses expression
  position so the old root check cannot hide a regression. See the
  [reader receipt](reader/reader-receipt.md). Four chapter runs passed
  7, 3, 2 and 3 blocks. Both editions rendered.

The [identity preflight](identity.lykn) now fails at the wrong-owner arm.
The [selection control](selection.lykn) passes through an opaque helper
first and observes the runtime distinction in both native modes. This is
the difference between a static guarantee and a defensive runtime check.
