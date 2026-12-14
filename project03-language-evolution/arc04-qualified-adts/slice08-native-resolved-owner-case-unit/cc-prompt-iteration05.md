# S08 delivery 05 — raw declaration barriers in lexical owner preparation

Follow up [delivery 04](cc-prompt-iteration04.md) from clean
`519b626bd2dcde60e9b00d74599292bf3dd31085`, tree
`5d5bdc14a33e2f1fd0db7e12230cb781798d8b08`. Same Luna 6 High CC and
Sol 6.1 High CDC in Autonomous Mode. Source/build checkout is
`.worktrees/contract-predicate-lowering` on `codex/adt-native-header-scopes`.
Root owns planning and release Git.

Independent static review held the candidate for a real native declaration
boundary. The actual before source accepts `(type let LetCase)`, then an
active ordinary alias to a distinct owner, then a function containing a
genuine raw `(let Alias 1)` and a later nested header annotated `:Alias`.
Native check and file compile return 0; the emitted function contains
`let Alias = 1`. In the candidate, the owner map contains the type owner
named `let`, and `observe_sequence` suppresses the raw declaration when it
passes that map's membership predicate into
`resolver::enclosing_declaration_sites_if`. That leaves the alias
incorrectly pointing to the previous owner. The same predicate is used
in the top-level `KernelPassthrough` owner projection. Solver scratch
contains the exact valid before witness at
`/private/tmp/lykn-s08-header-cdc.r4Smk09q/owner-head-raw-barrier.lykn`.

Make the raw projection distinguish ordinary visible bindings from owner
entries. Use the existing real `as_form_head` resolution before any scope
fallback. A named Type owner must never by itself suppress a genuine raw
declaration in the current compiler. Preserve compatibility for an
already-classified input without additional name tags where ordinary
shadowing remains relevant. Share the predicate or projection across the
two affected paths. Keep source aliases, match and grouped scopes, DTS
rendering, and runtime guard policy under the accepted design. Do not
broaden this correction into an owner/runtime namespace refactor.

Prove the original nested raw declaration blocks the active alias in the
following nested header. Include a top-level raw declaration which blocks
forward owner fallback, by observing a genuine field/header locator or
the actual DTS fallback. A genuinely value-bound head must still classify
as a call and must not create a declaration. Preserve original fixtures,
test attempts and existing compiler output paths. Run the focused tests,
exact canonical `make check` on the standard workspace build target and
committed citations. Use an actual fresh crate/CLI build and narrowly
authorized network access for the existing cold JSR checks as needed.
Return exact clean pin and build lease as soon as source and gates are
complete, then scratch report/archive. Commit only the named paths with
both contiguous trailers in one commit message paragraph.

Use Lykn for authored evidence logic. No Python execution is permitted.
Do not use Ruby, Fennel, handwritten JS/Node or another scripting language
as an evidence helper. NO-03/04/05 remain open.
