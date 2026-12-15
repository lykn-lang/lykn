# S10 delivery 20, native parameter default lowering

Repair the native Source default-expression gap recorded by
[delivery 19](artifacts/generator-live-defaults-delivery.md). Work in
`.worktrees/contract-predicate-lowering` on
`codex/adt-typed-boundaries-13`, starting from published release
`8c687e5451ed4266f6d2b43f2a329b243912b20c`. The Operator selected Luna 6
High CC and Sol 6.1 High CDC in Autonomous Mode. Root coordinates the
exact source commit and independent validation. Release promotion of
this repair is a separate action.

The frozen Source in `target/s10-native-default-macro-baseline/reported.lykn`
executes through public Source. Native checked and stripped compile it
to JavaScript containing `do(reset(...))`, which Deno rejects. The
smaller `ordinary.lykn` witness reproduces the same failure in a simple
ordinary formal. Original compilations and runtime exits are retained.
The release checkout's `d20-baseline-probes/overload-array-macro.lykn`
also shows successful user macro expansion followed by the same skipped
value lowering in an overloaded array default.

Trace the shared native Source pipeline before editing. The lexical
region inventory identifies the expression in each default, so use its
existing ownership and resolver tags. Lower each default through the
normal value-expression path before formal preparation feeds the
checked, stripped and native kernel JSON routes. Keep existing
macro expansion and phase ordering. Align affected ordinary and
generator callables when they share the failed preparation path. Check
each parsed leaf grammar that reaches that path. Keep the D19 storage
and eligibility decisions, original JS initialization timing and
fresh binding identity. Preserve name inference, lexical shadowing,
call-time effects, guarded first resume and formal control diagnostics.

Use the original nested witness without a saving-function workaround.
Verify ordinary and generator callables, synchronous and async,
object and array leaves, macro-looking locally bound heads, one-time
effects, earlier and later parameter visibility, escaped closure TDZ,
and absence of phase repetition that could disturb generated names or
binding roles. Check native checked and stripped JavaScript, native
kernel JSON through the existing isolated writer, and public and
browser Source as behavior comparators. Use the repository's existing
focused suites and add only the regressions needed to distinguish
candidate behavior. Preserve D19 and invalid formal-control witnesses.
Independent acceptance includes canonical `make check`, a fresh
precreated M6 receipt directory and exact affected emitter checks.

Read source AGENTS.md, the Rust and testing guidance, the Lykn callable
guide, and the [plan](slice-plan.md) and [ledger](ledger.md). Use Lykn
for evidence scripts, data and command construction. Shell handles
direct invocations and filesystem work. Python execution is outside
this assignment. Retain failures and exact evidence under ignored
`target/`. Return the lease before root commits or delegates review.
