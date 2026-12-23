# HP-01 through HP-04 · verified helper results

Read the [slice](slice-plan.md), [arc](../arc-plan.md), [ledger](ledger.md),
[closure rules](../../../project11-adt-research/artifacts/exhaustiveness-contract.md),
[M1 contract](../../arc17-parametric-module-interfaces/slice01-interface-contract-and-entry/artifacts/v2-interface-decision.md)
and [integration](../../arc17-parametric-module-interfaces/slice04-imported-consumers/integration.md).
Verify the actual worktree and branch. Use the existing named static
imports, M1 producer manifests, opt-in checked JS entries and v2
callable records. Preserve default paths. Keep the proof private to a
freshly validated producer build, independent of public metadata.
First send a concise design, then proceed with implementation. Share
any necessary change to the common source example with the lead.

## First executable case

The existing receipt.lykn defines Receipt<T>, Issued and Pending.
A separate helper module issues a receipt or returns Pending.

```lisp
(import "./receipt.js" (Receipt))
(func (issue T) :args (:boolean ready :T value) :returns (:Receipt :T)
  :body (if ready (Receipt:Issued value) Receipt:Pending))
(exports issue)
```

Import issue directly and via an alias and forwarding module. Test a
caller binding the result and exhaustively matching both cases with a
typed payload. Exercise strings and numbers, both branches and a
missing arm. Preserve the emitted binding, actual function call,
single evaluation and order. Do not rewrite the call into a constructor.

## Proof boundary

Admit a named, fixed, synchronous, explicitly typed function with a
single expression body in an inert helper unit. Start with rigid
parameter and builtin argument types and one imported applied return
owner. Prove direct qualified constructor returns and both sides of a
total conditional, including singleton contextual typing. Limit leaves
to typed parameter references or exact validated literals. Permit no
ambient reads, macros, JS or kernel escapes, calls to unchecked helpers,
mutation, incomplete branches, arbitrary explicit control flow or
extra declarations in this profile. Reject unsupported shapes before
granting evidence. Validate every definition even if unused. Prefer
existing typing and lowering over duplicated checking. Test that the
original source body produces the claimed output in each admitted mode.

Ground the callable reference in the defining export and lexical binding
through real forwarding, preserving applied owner identity and binder
scope. Carry facts only after checking argument obligations at actual
calls. A token supplies no type argument. A verified return cannot
resurrect invalidated payloads. No proofs from foreign declarations,
ordinary imports, a wire record or a copied product. Treat unsupported
uses conservatively. Do not weaken an existing diagnostic to gain a pass.
Keep default browser growth minimal. Prefer opt-in code paths.

## Ownership and oracles

Native CC owns Rust and Rust tests. Start at producer_verification/closure,
resolved_consumers, interface_sources and the CLI adapter. Produce real
JS and usable generic declarations. Check producer and consumer modes
independently. Public CC owns packages/lang, embedded mirrors and JS
tests. Start at producer-build.js, modules.js and the optional checker
integration. Never add a module compiler dependency to the ordinary
browser. No shared generated tree. Use target/m2/native and
target/m2/public respectively. Report the exact tests and unrun gates
there. Lead owns project files, follow-through, Git and full gates.

Compare a direct constructor, a proved call and a foreign declaration.
Test wrong branch hidden behind a true condition, wrong argument or
application, missing case, renamed imports, shadowed values, two
installations, a changed helper product and a stale mode. Test actual
ESM. Use strict TS for native. Keep unsupported cases explicit.
CDC independently rebuilds and varies each claim. Never use the
implementation test's own pass signal as the sole oracle.

Use Lykn for all authored helpers, scripts, orchestration, validators,
evidence processing, JSON and command construction. No Python execution
is permitted. No Ruby, Fennel, hand-written JavaScript tooling or other
substitute. Use shell only for direct invocations and simple filesystem
lifecycle. Ordinary product code and tests keep their existing languages.
Observe AGENTS.md, the collaboration framework and relevant guides.
Keep failed attempts. No Git writes, network, licence changes, Node,
npm or new dependencies by delegated contributors.
