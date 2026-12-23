# PV-01 · bind one compiler product to one source

Read the [plan](slice-plan.md), [entry result](entry.md) and
[producer handoff](../slice02-versioned-graph-readers/handoff.md).
Recheck the release base before starting. Work on a private linear
branch from the accepted reader. Refresh the product pins after any
rebase. Keep the Book as a read-only reference.

For the first increment, bind the exact successful strict unit, mode,
profile and emitted products in process. No caller may mint a receipt
by passing a graph, digest, claimed compiler ID or a tuple of strings.
Do not persist authority. Rebuild under the current compiler if the
original issuing context is absent. Resolve all relevant inputs or
diagnose their absence before trying to process a dependency. Show
the unchanged legacy and local paths, real write behavior and zero
producer execution during verification. Preserve the opt-in design.
Keep graph-wide routing, generic consumption and helper guarantees
out of this first increment.

Native CC owns the native build boundary. Public CC owns the separate
JS compiler path and matching embedded mirrors. Describe the proposed
input types, trust boundary, observable rejection and replay controls
before changing visibility. Independent CDC uses separate inputs,
compares products and alters facts one at a time.

Use Lykn for all authored helpers, scripts, orchestration, validators,
evidence processing, JSON and command construction. No Python execution
is permitted. No Ruby, Fennel, hand-written JavaScript tooling or other
substitute. Use shell only for direct invocations and simple filesystem
lifecycle. Ordinary product code and tests keep their existing languages.
Observe AGENTS.md, the collaboration framework and relevant guides.
Keep failed attempts. No Git writes, network, licence changes, Node,
npm or new dependencies by delegated contributors.
