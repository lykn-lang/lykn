# Native review iteration 03

Continue the [assignment](cc-prompt.md) from iteration 02. Read the
independent native01-focus.json, focus-native.lykn and both native01
sweeps in target/m2/review. Fix HP-03. A verified call must produce
real applied evidence for typed and inferred values through match and
payload projection. The helper can return either case. Keep its
family, substitution and field proof distinct. Ensure invalidation on
direct and aliased writes to mutable values, and no imported proof on
shadowed calls even under contextual typing. Compare with direct
constructors. Check the signature-call branch, match observation and
lexical resolution. Keep C3 and unrelated unknowns intact. Test correct
and wrong typed projections, mutation, shadowing, correct typed match
results and explicit and inferred bindings in both modes. Add durable
regression tests, repeat focused, fmt and Clippy, report evidence under
target/m2/native. Do not modify independent evidence. Signal early
when the updated CLI can be tested. No other Rust editor.

Use Lykn for all authored helpers, scripts, orchestration, validators,
evidence processing, JSON and command construction. No Python execution
is permitted. No Ruby, Fennel, hand-written JavaScript tooling or other
substitute. Use shell only for direct invocations and simple filesystem
lifecycle. Ordinary product code and tests keep their existing languages.
Observe AGENTS.md, the collaboration framework and relevant guides.
Keep failed attempts. No Git writes, network, licence changes, Node,
npm or new dependencies by delegated contributors.
