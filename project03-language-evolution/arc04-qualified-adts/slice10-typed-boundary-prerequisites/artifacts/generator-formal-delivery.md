# Checked generator object formals

Delivery 09 starts from [published release a9fe9cf0](release-catch-functions-promotion.md)
on `codex/adt-typed-boundaries-11`. Luna 6 High implemented the two
compiler paths with disjoint leases. Sol 6.1 High independently reviewed
the integrated checkpoint.

## Generator initialization and body entry

Checked named and anonymous generators with supported nested object
formals preserve their original generator and async-generator kinds.
An ordered, synchronous lexical arrow initializes the original
patterns during argument binding and records the selected values in
a private frame. A computed rest binding reads the fresh rest
array's own `length` property. The generator uses own numeric frame
fields to restore its locals on first entry, then runs the original
guards and body. This keeps getter effects and failures at the call,
guards on resume, and receiver, arguments, arity and iterator identity
in the existing callable. Unopened cancellation skips guards and
body. Native stripped compilation retains the original signature.

A distinct design trial used a fresh Symbol in a rest-array object
pattern. A prototype Proxy observed the lookup for that missing
property. The retained design uses the array's own `length` and
own frame indexes. The runtime oracle records the rejected lookup
and verifies no inherited lookup in the chosen implementation.

The kernel writer recognizes `(computed expression)` in an object
binding alias. Both compilers treat its operand as an expression
and the alias target as a binding. The retained failure showed a
protected write missed in a public generator formal. The final
compiler checks it in the parameter scope, preserves a genuinely
shadowed local, and checks a nested catch key where the existing
writer uses an alias binding pattern. No new Source form or
runtime dependency is required.

## Scope and exact verification

Default parameters and nested defaults can expose live parameter
bindings before generator body entry. Source rest has separate
array semantics. Those forms, typed selectors through iteration,
and formal/body binding conflicts retain their original lowering,
as do unsupported or ambiguous roles. Generator behavior under
those conditions and iterator-crossing formal projection remain
open in TB-02.

Exact source `5fe811c0c0c9191c9bca565e7f58815d9bafed92`,
tree `3984f4d03f868693f413da69c51065d889f1da88`, parent `a9fe9cf0`.

The first independent canonical run on `fcec332b` stopped because
its M6 receipt directory had not been precreated. The next run
on that same commit passed cold M6 and stopped at the public A6
dispatch rule. The independent replay also found a protected
write missed in a native nested catch key. Both gate attempts,
the compile-only finding, and the first source patch are in the
packet. [Correction 01](../cc-prompt-iteration09-correction01.md)
centralizes the structural key marker and visits executable catch
keys before adding catch-body declarations to scope.

The next candidate `d52db1dd` passed its canonical and bundle
gates but retained an unexpanded Source expression in a computed
formal key. A nested kernel assignment worked in native and
in the kernel writer, while direct public and browser compiles
left an unresolved prefix. The frozen public compiler accepted
the same expression in the ordinary kernel generator body.
[Correction 02](../cc-prompt-iteration09-correction02.md) places
computed kernel binding keys in the formal initialization
expression paths. It preserves the role of typed Source
declarations and adds an executable public/browser regression.

Before publication, release advanced to `c12e0da7` with the
`:void` admission changes. Both the upstream yield-type
admission check and the generator's selector tracking survive
the classifier conflict resolution and match the embedded copy.
The rebased publication candidate is
`a1145d8146f3a79a5ba0bbfbfc4eb5bea55329c4`, tree `6d19e681a89de2e0aa55812c98be70b533bbc528`.
Its independent composition review is recorded separately from
the accepted pre-rebase pin.

The first canonical run on the accepted pre-rebase pin passed. Rust included
1,335 native library tests. JS and Lykn passed 1,750 tests and 91
steps. Documentation passed 486 tests, with 15 skipped blocks
recorded. Six cold embedded M6 populations passed, including the
two generator tests and two public/browser steps. All 20 M6
comparisons and nine directly relevant embedded mirrors matched.
DD-37 measured 74,008 gzip bytes against the 81,920-byte limit,
648 bytes above the measured a9fe9cf0 parent.

The independent replay exercised actual native checked and stripped,
public, browser, and native kernel JSON consumed by the public
writer. It checked synchronous getter failures for both generator
kinds, cancellation before entry, async iteration, exact selected
values with a conflicting ambient binding, no inherited property
lookup, retained signatures, and protected-write and lexical-shadow
controls.

The final receipt audit recorded 84 compilation attempts, 28
expected compiler rejections, 52 runtime observations including
four preserved early errors, 20 checked output equalities, and
18 kernel transport runs. A computed-key side effect preceded
the later parameter's temporal-dead-zone failure across both
compilers and the kernel writer. The formerly failed Source
key now produces the same output in native, public and browser.
An intermediate audit expected the old accidental assignment for
a bare equals form. The corrected audit checks the ordinary
Source equality and the independent explicit assignment and
increment rejections. Both audit receipts are retained.

## Publication rebase

GitHub Actions passed for the new release base `c12e0da7`.
[Release CI run 49644011001](https://github.com/lykn-lang/lykn/actions/runs/49644011001)
The rebase range-diff records the classifier context change. The
rest of the generator patch applies unchanged. Independent rebased
composition replay covers the prior generator, TDZ, prototype, and
kernel transport witnesses. Six invalid named, anonymous, or async
generator sources yield 24 expected `:void` admission rejections
across native checked, native stripped, public and browser, with no
output artifacts. A valid named generator still stages on the
checked compilers and preserves the original native stripped
formals. All four routes agree on its result.

On the exact rebased candidate, the first `make check` passed.
Rust included 1,338 native library tests. JS and Lykn passed
1,754 tests and 91 steps. Documentation passed 486 tests with
15 skipped blocks recorded. All six cold M6 populations and
20 comparisons, nine relevant compiler mirrors, and the
concurrent surface module mirror passed. DD-37 measured 74,181
gzip bytes against the 81,920-byte limit.

The [generator replay packet](generator-formal-replay.tar.gz)
contains 5,253 files with SHA-256
`83299a3a52760a54e701c923b353d6b03971ad000f1375a41084973313caff10`. Extraction
reproduced all packaged files byte-for-byte. Start with
`s10-generator-formals/sol/rebased-a1145d81/review.md`.
The prior accepted and held reviews are beside it. The frozen
release compiler is identified by its receipt and can be
rebuilt at `a9fe9cf0`. The packet omits the copied executable.

The accepted generator checkpoint is published on its task branch.
The current `release/0.6.x` is `c12e0da7`. The bounded implementation
leaves the accepted [separate evidence checkpoint](evidence-phase-checkpoint.md)
available for the broader live-binding and iterator designs.
