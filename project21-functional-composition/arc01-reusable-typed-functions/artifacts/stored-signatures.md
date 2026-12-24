# What a stored function promises

[Arc01](../arc-plan.md) · [Rank-one callable decision](../../../project11-adt-research/arc03-parametric-type-contract/slice03-callable-relationships-and-gradual-boundaries/artifacts/callable-decision.md) · [Original observations](../../artifacts/inventory.md)

## D-2612-FSIG · Lead investigation before S02

A function guard establishes callability. A positionally typed use needs
evidence for the argument and for each normal result. This distinction
affects what counts as success in the original matrix.

```lisp
(func make-step :args (:number by) :returns :function :body
  (fn (:number n) (template "not a number " n by)))
(bind (:function (:number) :number) step (make-step 2))
(console:log (step 40))
```

Both native modes accept this and print `not a number 402`. The original
`factory-use` happens to print 42 through the **same broad boundary**.
A test that requires every compiler to print 42 for that particular source
would reward a missing check. Keep the original input. Reject unsupported
narrowing at the precise binding, retain the broad-to-broad control, and
require the fully annotated adder to produce 42 in S03. Keep the original
generic identity specialization and independent direct uses intact.

| Family | c69dbae3 | Acceptance guidance |
| --- | --- | --- |
| valid, context-by, exact-in-local | Native returns 42. Public and browser reject the bind form. | Test standalone, with a generic neighbour, and in a function. Identify any distinct local lowering prerequisite. |
| wrong-arg, arity-mismatch, wrong-skipped, host-to-string | Native diagnoses callback conflicts. JS rejects the form. | Diagnose the mismatch even on a skipped arm, with no execution required. |
| wrong-input, context-bad, alias-wrong, return-slot | Native diagnoses the use. JS rejects the form. | Keep exact evidence through calls and simple aliases, respecting binding identity. Check that diagnostics blame a callable or value. |
| broad-valid | 42 everywhere | No change to ordinary broad functions. |
| incorrect-broad, host-existing, opaque-call | Both native builds accept. The real host constructor String produces a string. JS rejects the form. | A broad declaration, external value or unknown normal return cannot alone supply a fixed signature. Preserve ordinary interop without such a claim. |
| known-result | Native runtime guard throws on a number returned as a string. Stripping prints 42. JS rejects the bind form. | Track the direct slot call inside an ordinary annotated return separately from proving a factory. Avoid widening ordinary inference throughout the language. |

## Approach for the compiler review

- Public currently exits `validateParametricTypeModule` early in two
  places without a generic declaration or graph. A generic neighbour
  alone is insufficient. The specialized bind handling in
  `packages/lang/expander-core.js` recognizes a named generic initializer.
  Reuse the parsed exact signature, existing contextual `fn` inference,
  comparison and lexical call checks. Require proof before erasing an
  annotation to a function guard. Share validation paths to stay within
  the 112 KiB browser cap. Keep quoted data and shadowed heads inert.
- Account for the captured numeric offset. Existing Public arithmetic
  checks in a callback only admit a literal offset. Do not infer a
  number from an unknown, reassigned or shadowed operand.
- Native `analysis/parametric_construction.rs` has `check_initializer`,
  `infer_inline_function` and `check_direct_call`. An unsupported
  initializer can yield no fact without a diagnostic. Preserve an
  existing conflict, give a useful error when evidence is missing, and
  distinguish a definitely abrupt body from an opaque normal result.
- Keep exact stored values separate from factories that return them.
  No new syntax, package, import authority or generic generalization.
  Check the [Book's stored identity example](https://github.com/cnbbooks/lykn/blob/34fc767/src/part2/chapter7/1-func.md#L115-L118)
  and real examples before claiming compatibility.

## Reproduction

[Lead probes](stored-baseline.tar.gz) SHA-256
`5cc2a88accdb7c3102fe4866d724d787599415ca532fdaef273cd0583993fd56`.
In lang/.worktrees/p21-a01-callbacks on codex/p21-a01-callbacks,
at c69dbae3 with release CLI, built packages and cached Deno 2.9.6,
extract in an empty `target/p21-lead`. From the checkout run

```text
deno run --config project.json --cached-only --allow-read --allow-write=target/p21-lead/probes --allow-run=deno,bin/lykn target/p21-lead/observe.js
```

Read `probes/observations.json` alongside `probes-base.json` and the
generated output. The initial 12 inputs are retained as `probes-old.*`.
The expanded run has 18 × 4 observations, including two invalid test
inputs (`host` and `opaque` use an unbound js receiver). Exclude those
two from substantive conclusions. Their replacements use real host
values. Each log lists native check status first, then the route's compile
and execution status. Public and browser entry points ran in Deno.
This is lead discovery evidence, separate from independent validation.
