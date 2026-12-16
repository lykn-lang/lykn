# Preserve macro expansion inside scoped destructuring defaults

Read [iteration 03](cc-prompt-iteration03.md),
[iteration 04](cc-prompt-iteration04.md) and the
[surface contract](../artifacts/scoped-let-design.md#surface-contract).
Batch this confirmed SC-01 defect in the same compiler correction.
Ownership, endpoints and initial pin stay with the current task.
The reviewer reproduced this with the real public JS compiler at
`15196ca1`. CDC reproduced it through the real native CLI. Both
generate an unresolved `fallback()` at the pattern default and fail
when the resulting program runs. On original native pin `0ad98903`,
an ordinary `bind` destructuring default with the same macro prints
`40`.

```lykn
(macro fallback () `40)
(console:log (let ((array (default x (fallback))) #a()) x))
```

Keep binding targets structural. Walk the executable defaults using
the existing pattern-specific expansion policy with the visibility of
earlier pairs. Preserve surrounding lexical resolution, names, default
timing and exactly-once effects. Add real native and public runs of
the default case with the required stdout `40`. The native
`.lyk` witness for iteration 03 is
`(let (array first) (array 42)) (console:log first)`, with stdout
`42`. The `.lykn` loop witness is
`(for (let (array index) (array 0)) (< index 2) (++ index) (console:log index))`,
with lines `0` and `1`. Both passed at baseline and failed on
`15196ca1` because `array` in the initialization expression was
misresolved as a variable. Keep explicit kernel patterns in the matrix.

Use the same owning scope, source and mirror discipline, focused tests
and exact-pin final gate. Use Lykn for authored research tools and
helpers, scripts, orchestration, validation, evidence processing, JSON
and command construction. Shell is for direct invocation and simple
filesystem lifecycle. No Python execution, fake substrate, added
permissions, safety bypass, Git identity change or external action.
