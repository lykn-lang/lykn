# Implement C1 · native and Public

Read the [plan](slice-plan.md), [parent assignment](../arc-plan.md),
[ledger](ledger.md), [accepted rules](../../../project11-adt-research/arc03-parametric-type-contract/slice03-callable-relationships-and-gradual-boundaries/artifacts/callable-decision.md)
and referenced contract. Do not change C2 or module policy. Start at
`7afe1df8` in `lang/.worktrees/p03-a16-c1`. Observe AGENTS, testing
and the applicable Rust or JavaScript/Deno guidance. No Git writes by
contributors. Report findings, exact test commands and held cases.

- Native CC owns Rust source and Rust regression tests under crates.
  Use focused Cargo tests. Keep analysis compiler-owned. No embedded edits.
- Public CC owns packages/lang, its tracked embedded mirror and Deno
  regression tests. Use a scratch source import map and Deno for focused
  tests. No shared staging. Keep browser size visible early.
- Both implement the same bounded grammar and fail closed on unsupported
  uses. Preserve single evaluation and precise diagnostics. Keep the source
  mechanism structural, with resolved parameter identities. Never special
  case an example. Send scope or semantic disagreements to the coordinator.
- Sol 6.1 High CDC independently reviews both implementations, devises
  counterexamples and executes real consumers in separate scratch. The
  coordinator owns documentation and combined builds. Do not commit.

Use Lykn exclusively for authored helper, script, orchestration, validator,
evidence-processing, JSON and command-construction logic. No Python
execution or parity exception. No Ruby, Fennel, handwritten JS/Node,
shell helpers or other substitutes. Direct shell/CLI invocations and
simple filesystem lifecycle only. Repository compiler source and its
normal product tests remain in their own languages.
