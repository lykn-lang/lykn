# What a returned closure promises

[Arc01](../arc-plan.md) · [Finite offset](offsets-and-scope.md) ·
[Release](release-72d9a31c.md) · [48 inputs and reports](s03-baseline.tar.gz)

The lead used a clean archive of `codex/p21-a01-callbacks` at 72d9a31c
and the matching freshly validated release CLI. All four compile routes
are exercised per source with one native check. The browser entry runs
under Deno. An emitted program must also run and give the expected value.

## Separate construction from use

```lisp
(func make-step :args () :returns (:function (:number) :number) :body
  (bind by 2)
  (fn (:number n) (+ n by)))

(bind step (make-step))
(console:log (step 40))
```

The native compiler produces 42. It rejects a second, explicit annotation
on the binding as unproved. Leaving the binding plain and passing a string
throws with checks but produces `tea2` when stripped. Omitting the input
gives NaN when stripped. A contradictory ordinary return and a skipped
invalid call also get through. Public and browser reject the return list
itself or require an applied owner. An unrelated generic identity changes
even native admission. Compare the sources named plain, fixed, args, arity,
local-wrong, skip and near-id.

A good control for the declaration is the same factory with an arbitrary
numeric offset. A call using 2 does not prove that the factory works for
every permitted offset. Opposite infinities give NaN. The variable case
isolates this from the separate question of whether the expression
`Infinity` has checked evidence as an argument.

## Fix one type per factory call

```lisp
(func (capture A) :args (:A value) :returns (:function () :A) :body
  (fn () value))

(bind answer (capture 42))
(bind label (capture "tea"))
(console:log (answer) (label))
```

The baseline rejects this definition. The expected result is `42 tea`.
Each factory invocation chooses its own type. A stored alias cannot choose
again. Nor can the body substitute a constant, a shadow or a different
type parameter. Test a zero-argument closure and one taking an argument
whose type comes from the outer declaration. Retain the existing checks
on generic values after writes and callbacks. A stable immutable binding
can refer to an object that another alias can mutate. Preserving abstract
type parameters across all effects would break existing guarantees.

## Preflight results

The initial diagnostic screen covers 26 factory cases and 22 contrasts.
It reports 22 expected runs, 36 candidate rejections and 118 differences.
The remaining 16 observations are for separate inspection. The screen
requires the expected result or an error in a relevant category. An
unrelated error is never sufficient for acceptance. Inspect the source
site, diagnostics and emitted code, especially where a generic failure
can mask an unrelated missing check. These counts do not establish
independent acceptance or count distinct bugs.

* `explicit` hits the known NE-C05 terminal return defect. In native
  output the result initializer contains an extra return keyword.
* `module` tests how far stable outer evidence travels into a factory.
* `arbitrary` can fail at the argument rather than the declaration.
* `guarded` compares a finite runtime guard with static proof. The
  existing broad contract remains a separate control.

The exact 192 input/route pairs, generated JavaScript, check and run
reports, Lykn generators and scoring source are in the packet. Its
SHA-256 is `24978f9fc10e510acdb4fe423696b3e91f97366a737fabbd230b56f275ffa683`.
The following exited 1 with the original mismatch list from a clean
extraction, reproduced byte for byte.

```sh
deno run --no-config --allow-read=base score.js base/export/target/p21-lead/factories base/export/target/p21-lead/extra
```
