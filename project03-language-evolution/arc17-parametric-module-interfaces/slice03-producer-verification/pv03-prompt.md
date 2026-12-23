# PV-03 · verify the resolved producer closure

Follow the [contract](build-contract.md) and [matrix](../slice01-interface-contract-and-entry/artifacts/compatibility.md).
Begin after PV-02. Private native and Public compiler modules only.
Keep S04 activation and M2 helper claims closed.

1. Define the adapter input before coding. The trusted host supplies
   the complete resolved inputs, including source, exact module IDs,
   literal specifiers and targets, expected products and build options.
   The compiler owns authority over derived descriptions and bindings.
   Rebuild with the same issuer on reuse or validate every fact again.
   Reject a claimed graph without the inputs to establish it.
2. Use real sources for a defining file and a pure forwarding file.
   Resolve exact named imports, including local aliases, against the
   immediate exports. Prove every edge, including unused dependencies.
   No guessed host search paths. No side effects or macros. Diagnose
   unsupported forms. Keep the ordinary v1 path intact.
3. Emit actual ESM live forwarding for the namespace, token and cases
   using the true immediate names. Native also emits corresponding
   declarations. Preserve each original owner reference and per-owner
   ABI through a rename and two hops. Re-read the composed graph with
   S02. Include only the reachable closure. Reject conflicts, cycles
   without a definition, unresolved or duplicate bindings, duplicate
   identities, private names, extra records, unsupported profiles,
   changed dependencies or resolutions, wrong mode, stale bytes and
   receipts from another instance. Include identifying diagnostics.
4. Test a diamond, two installations of identical source, distinct
   query and fragment identities, renamed and direct aliases, and
   unselected v1 partners. Validate the staged products without
   evaluating dependencies. A separate runtime test loads the actual
   files and compares tokens, constructors and singleton objects.
   Recheck all previous negative controls. Use no ambient filesystem
   resolution in the pure compiler. Report remaining adapter limits.

Use Lykn for all authored helpers, scripts, orchestration, validators,
evidence processing, JSON and command construction. No Python execution
is permitted. No Ruby, Fennel, hand-written JavaScript tooling or other
substitute. Use shell only for direct invocations and simple filesystem
lifecycle. Ordinary product code and tests keep their existing languages.
Observe AGENTS.md, the collaboration framework and relevant guides.
Keep failed attempts. No Git writes, network, licence changes, Node,
npm or new dependencies by delegated contributors.
