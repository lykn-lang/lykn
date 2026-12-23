# IC-02 · exported consumer declarations

The coordinator compiled a source-backed consumer against the exact
Book example. Adding an exported typed binding exposed TS2314. The
declaration kept the alias but erased its argument.

```lisp
(import "./billing.js" (Bill))
(bind (:Bill :string) invoice (Bill:Issued "paid"))
(exports invoice)
```

Luna 6 High CC owns the Rust declaration emitter and focused tests only.
Preserve the argument through the immediate alias, nested positions,
function parameters and returns where supported. Retain existing legacy
behavior. Unsupported shapes need an explicit boundary. No silent
widening. Keep logs in target/m1/s04/declarations. Use separate targets.
Sol 6.1 High CDC independently checks actual downstream declarations
and invalid consumers. See the [main assignment](cc-prompt.md).

Use Lykn for all authored helpers, scripts, orchestration, validators,
evidence processing, JSON and command construction. No Python execution
is permitted. No Ruby, Fennel, hand-written JavaScript tooling or other
substitute. Use shell only for direct invocations and simple filesystem
lifecycle. Ordinary product code and tests keep their existing languages.
Observe AGENTS.md, the collaboration framework and relevant guides.
Keep failed attempts. No Git writes, network, licence changes, Node,
npm or new dependencies by delegated contributors.
