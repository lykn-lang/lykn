# CC assignment · Arc08 S01

Implement both grouped statement forms in the dedicated Lykn worktree named
in the slice plan. Another contributor owns planning and an independent
reviewer owns acceptance. Preserve concurrent work. Commit only your source
and test paths using both repository trailers and existing Git identity.
No pushing, merging, publication or changes to the Book or formatter in S01.

## Contract and implementation route

- Match `(multi-set! ((place value) ...))` and
  `(multi-swap! ((target updater extra-arg ...) ...))`. Require one outer
  nonempty list operand. Deny additional operands and malformed clauses, with
  source spans for the clause where possible. Apply the corresponding ordinary
  `set!` or `swap!` operand validation per clause.
- Lower as a real statement sequence or explicit block of the existing
  assignment lowering. Value operands retain their original binding identities
  and expression context. Generated operations use intrinsic identity so a
  user binding named `set!` or `swap!` does not capture them. The new heads
  follow ordinary lexical form dispatch, including calls to a user binding
  that shadows a new name, and both names are surface forms without kernel
  changes. Traverse list and clause syntax without treating data heads as
  calls or quoted authoring forms as executable code.
- Keep each unit evaluation behavior exactly as in that compiler's ordinary
  operation. Native `swap!` currently accepts a complex target whose lowering
  can evaluate it more than once. Public `swap!` requires a symbol. Preserve
  those established behaviors and document the distinction in results.
  Later operations observe completed earlier writes. A throw stops the
  sequence. Earlier writes remain applied and later operands stay unevaluated.
- Admit grouped forms in statement positions including as the final/sole form
  of an effect-only unannotated, `:any`, or `:void` callable body. Emit a
  legal block body for an otherwise concise callback. Where a result is
  genuinely consumed (bind initializer, argument, explicit return, predicate,
  value-producing branches, checked non-void return) reject the grouped form
  with a source diagnostic. The new forms yield no implicit result. Cover
  nested statement bodies and async operand evaluation using existing
  context rules. Preserve ordinary `set!`, `swap!`, and `do` behaviors.
- Inspect native classifier dispatch and surface AST, semantic/lexical role
  walkers, and the statement and return paths in emitter forms. The public
  equivalents are `packages/lang/classifier.js`, `surface*.js`, binding and
  expander/compiler dispatch. Reuse existing operand validators and emitters
  with typed arguments, avoiding a synthetic expansion into user-resolvable
  symbol heads. Update the materialized embedded sources through the
  repository's normal route and check the real browser-capable compiler entry.

## Test oracles and return

Use the real compilers and runtime. For shared valid inputs compare observable
trace, results and effects against explicitly repeated operations. At minimum
check one/three clauses, repeated property/cell targets, effectful right
sides, updater invocation order, additional arguments and a throw after the
first completed operation. On native include a complex target control against
ordinary `swap!`. Test malformed list/arity and targets, binding/call/return
value rejection, a sole-body callback that applies writes and yields
`undefined`, and lexical shadowing. Include proper client compile or
materialized compiler evidence where maintenance affects these routes. Avoid
mocked behavior and second compiler implementations.

Before edits read the slice plan, ledger and this prompt in full, and the
parent arc's Surface proposal. Load applicable source `AGENTS.md`, the Lykn
skill Bindings & Mutation section, Rust core/anti-pattern, JavaScript/Deno
compiler guidance and testing discipline. Inspect exact ordinary mutation
classification, lowering and binder paths in both compilers. Return a concise
source contract readback, exact source commit, scope and actual commands,
exits, denominators and remaining limitations to CDC. Keep verification
outputs in the task scratch or ignored target paths. Research tooling is
authored in Lykn. Use shell/CLI only for direct invocation and simple file
lifecycle. No Python execution, wrappers, or alternate scripting-language
research tooling is authorized.
