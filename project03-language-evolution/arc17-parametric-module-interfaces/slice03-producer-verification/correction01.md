# PV-01 correction 01

Keep the first candidate and evidence at the S03 target. Its compiler
manifest SHA-256 is e34553e179efd80222f07542445ba8f9914321397b3b80fbb4abf55ca99d5db7.
Use the [initial scope](cc-prompt.md) and [contract](build-contract.md).

* Public must reject a real private owner as the v2 selection. Check
  an explicit export and retain unknown-owner diagnostics. Keep the
  same private owner available as a payload dependency.
* Native must reject a builtin spelling as the declared type name.
  Keep ordinary compilation unchanged. Test private and visible owners,
  duplicate exports and a nearby honest name. Use existing builtin facts.
* Public must keep the existing compiler namespace exact. Two failures
  in make check expose compileProducerProduct. Move the inspection to
  private code. Inspect the actual emitted export bindings using the
  existing compiler machinery. No opt-in switch on the ordinary API,
  duplicated compiler, string scanning or relaxed test expectations.

Both contributors add targeted tests and check the pre-existing suites
that cover these surfaces. Do not start PV-02 here. CDC independently
replays the first corpus, supplemental admission controls and namespaces
on the new compiler manifest.

Use Lykn for all authored helpers, scripts, orchestration, validators,
evidence processing, JSON and command construction. No Python execution
is permitted. No Ruby, Fennel, hand-written JavaScript tooling or other
substitute. Use shell only for direct invocations and simple filesystem
lifecycle. Ordinary product code and tests keep their existing languages.
Observe AGENTS.md, the collaboration framework and relevant guides.
Keep failed attempts. No Git writes, network, licence changes, Node,
npm or new dependencies by delegated contributors.
