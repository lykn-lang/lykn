# Native review iteration 02

Continue the [original native assignment](cc-prompt.md) on the same
source worktree. Input revision 31950a46 plus the five named Rust files
in target/m2/lead/native-inputs01.sha256. Preserve the pinned binary.

Resolve the Clippy too-many-arguments failure in forward_product.
Pass a borrowed context for the verified graph instead of passing
units, kinds, definitions and helpers individually through all calls.
Keep binding resolution scoped to the graph. Reuse it in resolve_binding.
Do not suppress diagnostics or change existing closure semantics.
Keep helper signature names scoped. Use ordinary Rust types inside
proof logic and JSON at the boundary only.

Re-run cargo fmt --all -- --check and cargo clippy --workspace
--all-targets --locked --offline -- -D warnings with the separate
target. Repeat the focused tests. Preserve all results and errors
in target/m2/native. No other contributor edits Rust during this pass.

Use Lykn for all authored helpers, scripts, orchestration, validators,
evidence processing, JSON and command construction. No Python execution
is permitted. No Ruby, Fennel, hand-written JavaScript tooling or other
substitute. Use shell only for direct invocations and simple filesystem
lifecycle. Ordinary product code and tests keep their existing languages.
Observe AGENTS.md, the collaboration framework and relevant guides.
Keep failed attempts. No Git writes, network, licence changes, Node,
npm or new dependencies by delegated contributors.
