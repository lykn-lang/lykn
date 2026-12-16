# Resume with built-in hygienic scoped let expansion

Read the complete [original assignment](cc-prompt.md), [slice
plan](slice-plan.md), [ledger](ledger.md), [updated design](../artifacts/scoped-let-design.md#built-in-hygienic-expansion),
and source AGENTS.md. The Operator resumed this slice with the same
Sol 6.1/high and Luna 6/high roles. Working source is still
`codex/scoped-let`, `~/lab/lykn/lang/.worktrees/scoped-let`, clean at
`0ad9890341de5350f9da662a52d8a9bd0f91ac70`. No implementation
candidate existed at pause time. Verify clean scope and give a brief
readback of the new lowering requirement before dependent edits.

Use a built-in, macro-style expansion that owns a local lexical
body. Lower each pair with its initializer evaluated outside the
target's region, then introduce the immutable target in the next
region. Use established hygienic identity/temporary creation and
protected compiler operation roles. The updated design gives the
worked ordering. Reuse ordinary binding, pattern and completion
logic. The exact representation, staging optimization, and common
helpers remain implementation decisions.

The expansion needs an always-run surface route. The native
`expander::expand` fast path returns reader forms unchanged when no
macros or macro imports are present. Preserve an ordinary native
compile/check path for the form, and route macro-created `let` through
the same semantics. Public JS and its touched embedded mirrors must
match those semantics. Bare surface `let` and the explicit kernel
escape keep their separate roles.

Strengthen the existing oracles with a no-macros surface program and
one macro-produced program. Verify (1) the outer value survives an
inner self-shadow initializer, (2) an earlier initializer sees an
outer value even when a later pair shadows it, (3) reserved identifiers
are rejected while ordinary form shadowing works, and (4) generated
operations retain their identity if `bind` or `do` is already a legal
lexical name. Retain the exact typed, destructuring, discard, completion,
kernel, and documentation checks from the initial assignment.
The green baseline is comparison evidence; it does not cover the
new feature. Run the planned real gates at the candidate.

Own the same compiler, mirror, test and documentation paths.
Keep the original prompt and earlier evidence. Commit the candidate
locally on the task branch with normal hooks, explicit paths, existing
identity and both trailers. Use Lykn for any authored research helper,
script, orchestration, validator, evidence processing, JSON or
command-construction logic. Shell is for direct commands and simple
filesystem lifecycle. No Python execution, fake substrate, extra
runtime grants, safety bypass, Git identity change, integration,
remote action or scope expansion is authorized.
