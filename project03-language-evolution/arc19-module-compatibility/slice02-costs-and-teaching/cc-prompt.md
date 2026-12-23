# CT-01 · Measure the current emitted programs

Read the brief, [plan](slice-plan.md), [ledger](ledger.md), [arc](../arc-plan.md)
and the compiler AGENTS.md fully. Read the Lykn skill, guides 05 and 15
on producers, the real examples/surface/imported-receipts and
[earlier delivery](../../arc18-imported-helper-evidence/slice02-composition-and-teaching/replay.md)
before measuring. Work only under target/m3/cost in
lang/.worktrees/p03-a19-m3 at 6f2774dd. Use the same integrated
lang/.worktrees/0.6.x/bin/lykn, its verified target/lykn/dist/project.json
and Deno 2.9.6. No need to rebuild the compiler or touch other trees.

Compare real exported generic Receipt<T> produced in mutable and
frozen-outer profiles. Include checked and stripped native and checked
JS module entry using the staged package. Compare one application with
multiple type arguments, constructor identity and effect order. Measure
emitted producer and client sizes, minified Deno bundles used and unused,
gzip and actual executions. Include a genuinely unused static import
and an absent import control. Measure repeated allocation with escaping
fielded values, observed distinct instances and singleton sharing, plus
warmed throughput with repetitions. State exactly what is measured,
denominators and variability. Do not infer heap bytes from allocation
counts. Use the real compiler output and no hand freezing. Do not use
a timer result as a test threshold. Characterize overhead without
changing code. Retain original failed trials, inputs, generated JS,
commands, outputs and a concise cc.md. Avoid heavy benchmark load while
the other contributor runs. Inform coordinator when ready for review.
This is a single unreleased 0.6 graph. No historical installer work.

Use Lykn for all authored helpers, scripts, orchestration, validators,
evidence processing, JSON and command construction. No Python execution
is permitted. No Ruby, Fennel, hand-written JavaScript tooling or other
substitute. Use shell only for direct invocations and simple filesystem
lifecycle. Ordinary product code and tests keep their existing languages.
Observe AGENTS.md, the collaboration framework and relevant guides.
Keep failed attempts. No Git writes, network, licence changes, Node,
npm or new dependencies by delegated contributors.
