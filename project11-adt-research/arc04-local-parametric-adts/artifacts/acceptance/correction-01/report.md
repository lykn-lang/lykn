# CC correction 01

Source worktree `lang/.worktrees/p11-a04-unused`, branch
`codex/p11-a04-unused`, base `64b8b2e8`. No commits. The canonical
and tracked embedded `surface-type-context.js` compared byte-for-byte.

The [original fixture](unused.lykn) produced invalid duplicate
`function Value` declarations on both release Public and browser
routes. Both executions exited 1, as recorded in [Public](before-public.log)
and [browser](before-browser.log). After the change, both routes emitted
only `console.log("ok");`, and both exited 0 with `ok`. See the
[Public](unused-public.js) and [browser](unused-browser.js) outputs and
their [Public](unused-public.log) and [browser](unused-browser.log) logs.

The fix drops lowered flat forms for inactive local generic owners after
validation. Active owners retain the existing namespace and producer
selection paths. Legacy owners and separately bound names remain intact.
The focused tests execute neither, either and both owners, shared cases,
singleton identity, a separately exported binding and a legacy case.

The [related run](related.log.gz) passed 77 tests across construction,
declarations, callables, frozen producers, subject evidence and exports.
The [first related run](related-first.log.gz) passed 76 and failed one
obsolete assertion expecting leaked flat generic functions. Its expectation
now checks erasure. The [first focused run](focused-first.log.gz) used an
untyped singleton in the fixture and correctly rejected it. The
[configuration failure](focused-config-failure.log) preceded adding the
browser import map. The final [focused run](focused.log.gz) passed.

The raw free identifier and flat export remain outside the qualified
constructor contract. Both [free](free.lykn) and [export](export.lykn)
fixtures emit the same undeclared reference on native, Public and browser.
All three free executions exited 1 with ReferenceError and all three
export executions exited 1 with an undefined-export SyntaxError.
The [free Public](free-public.log) and [export Public](export-public.log)
logs illustrate the limitation. A separately declared and exported
`Value` executes successfully in the focused test. No new syntax or
diagnostic policy was introduced.

Tests used a private Deno import map pointing directly to the source
packages under this worktree. No shared outputs were rebuilt. Full
validation, distribution and size remain with the coordinator.
