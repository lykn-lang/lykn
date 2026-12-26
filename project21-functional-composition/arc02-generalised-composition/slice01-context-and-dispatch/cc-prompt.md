# S01 implementation assignment

[Plan](slice-plan.md) · [Cases](ledger.md) · [Settled operators](../../artifacts/design.md#shared-language-contract)

Use the Arc02 pins and roles. CDC directs the existing CC, then verifies
independently. Check the clean source branch, language and Book delivery
receipts, the repository instructions, collaboration-framework, Lykn
skill, guides 06 and ADT examples, applicable verification and testing
guidance. Give a concise readback of the boundaries before implementation.
Keep work bounded to the following private control. No Python execution
or new non-Lykn helpers, no Node, installs, compiler changes or commits.

Implement an executable reference for CT-01/02 in Surface Lykn under
`lang/.worktrees/p21-a02-composition/target/p21-cc/contexts`. Use
`lang/.worktrees/0.6.x` CLI 692c6bdd and private staged packages.
The previous S05 observers and captures are in the task predecessor's
`target/p21-cdc/s05`. Use separate CDC scratch. No shared build writes.

Use one general value join and saved composition, passing an explicit
implementation function as the extra argument in this control only.
E.g. join-using takes a context value, next stage and implementation.
compose-using takes first, next and implementation, returns one closure
performing join-using on the first result and next. The settled target
is still two-argument `>>=` and `>=>`. Avoid pretending this control
establishes public syntax. Each local implementation should own its
own cases via match. Include Option, Result and a deliberately different
family such as a Writer that combines its notes in order on both steps.
Require no central switch on names, tags or declaration order. Aim for
precise types. A broad function or dynamic slot at the common boundary
is permissible solely as an isolated execution control, explicitly
marked. Lead separately tests checked generic and implicit forms.

Use one file that contains all three cases. Confirm no stage executes at
construction, repeated calls receive distinct inputs, zero reaches the
second step, None and the original Err skip it, later errors are distinct,
and Writer retains both notes in order. Confirm exact stdout and original
error identity. Include at least one order-sensitive or wrong-output
counterexample for the scoring. Ensure outputs qualify as a real test
of continuation, not three repeated callbacks that ignore values.
Preserve each attempt, results and command lines. Check native, native
stripped, Public and browser entry under Deno using the existing observer.
No new package work. CC reports to CDC. CDC owns CT-01/02 disposition,
independent evidence, numbered follow-ups, readback, retrospective and
verification in the slice. Report the private input path to lead early.
Lead owns CT-03 and CT-04 design comparisons and overall review. After
reviewing the lead's materials append an independent disposition of them.
