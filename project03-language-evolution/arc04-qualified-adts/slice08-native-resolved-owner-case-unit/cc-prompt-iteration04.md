# S08 delivery 04 — native function headers and nested scope facts

The operator authorized these native owner lookup changes in Autonomous
Mode, with Luna 6 High CC and separate Sol 6.1 High CDC. This is the
follow-up to [delivery 03](cc-prompt-iteration03.md). Use
`.worktrees/contract-predicate-lowering` on `codex/adt-native-header-scopes`
at `72c7e3e5140e9f0043c27ae02f8fcca3bb2a1830`. CC has source and build
authority only on handback from the preceding release review. Root owns
planning and release Git.

Read the [slice plan](slice-plan.md), [ledger](ledger.md),
[header design](artifacts/native-header-and-nested-owner-design.md),
source AGENTS.md and applicable Rust, testing and Lykn guidance. Recheck
the actual source locations before editing.

## Deliver

1. Add private native header capture to the existing owned semantic unit.
   Use exact raw annotation spelling and the unit-owned `OwnerRef`.
   Capture under the incoming scope plus the named recursive function's
   ordinary binding, before introducing its parameters. Builtins keep
   their current meaning. Include parameters (simple, default, rest and
   destructured), returns and yields where the corresponding classified
   header is in the supported routes. For classified default/contract
   expressions and nested bodies, follow the binding phases described in
   the design. Preserve existing field capture.
2. Consume the captured names in the normal exported/inline-exported
   named `func` DTS output. Use the same type formatting for leaf types
   in destructuring. Preserve the public standalone DTS helpers, overload
   order, comments, missing return warnings, and fallback spelling.
3. Implement bounded nested preparation for real function bodies, direct
   bind initializers and genuine nested `do` and match clauses. Use the
   existing structural roles and isolate those scopes. Capture a header
   by the actual source occurrence in the immutable owned forms, never by
   raw spelling or source span alone. Grouped RHSs observe earlier pairs
   only. Use a configured private locator and reclassify recovered raw
   forms through the same structural classifier as native emission in
   a direct proof. Match-bound names and arguments are ordinary. Preserve
   exact normalization distinctions, discarded params and external
   destructure keys. Include a real sibling-shadow/branch-isolation
   fixture and distinct same-span occurrences. Report supported paths and
   any remaining reconstruction routes by name. Leave runtime policy and
   public compiler paths with their existing behavior.

## Verify and return

- Rerun the actual linked baseline specimens with the accepted base and your
  final binary, including native check, checked/stripped JS and kernel JSON,
  real declarations and the separate ordinary nested runtime. Show both
  positive declaration name changes and raw fallback under a later alias,
  ordinary/import shadow, recursive own name and builtin precedence.
  Deno's no-remote/no-npm TypeScript checker must pass the positive generated
  declarations. Include named export, inline export and overload controls.
- Use genuine unit/nested raw forms for scope proofs. Exercise a local alias
  from a preceding body statement, a parameter or match shadow, scope
  restoration, grouped pair source order, exact spelling, failure/fresh
  preparation, and cloned nested syntax from the same owned occurrence.
  Preserve field replay and evaluate ordinary runtime as a distinct fixture.
- Run focused native analyzer/DTS/CLI tests, formatting, exact canonical
  `make check` and citations at the committed pin. Preserve stdout/stderr,
  warnings, counts and attempted failures. Task-owned caches and authorized
  narrow network retry may be needed for existing cold JSR tests.
- Use Lykn for any authored evidence logic. No Python execution is
  permitted and do not use Ruby, Fennel, handwritten JS/Node or any
  substitute scripting helper. Normal shell invocations and Make/Cargo
  contributor targets are appropriate. Commit only named paths with the
  two contiguous mandatory trailers. Return the clean exact pin, report,
  raw replay and source/build lease. NO-03/04 advance only by the evidence
  and NO-05 remains open.
