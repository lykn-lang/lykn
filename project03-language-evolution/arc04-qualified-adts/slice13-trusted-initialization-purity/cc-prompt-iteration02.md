# Iteration 02 — Native initializer provenance and writer emission

Operator authorization, 2026-12-18. Autonomous Mode, Sol 6.1/high
coordination and independent review, Luna 6/high implementation. Work from
`df4673399c0c069edaeef44d577e63123d1920ea` in the reserved
`codex/s13-trusted-initialization-purity` compiler worktree. The preceding
[output isolation receipt](artifacts/native-output-isolation.md) establishes
the entry point. Apply the host boundary in the
[stable-host proposal](artifacts/stable-host-build-proposal.md).

1. Follow the authenticated activated declaration in
   `crates/lykn-lang/src/emitter/forms.rs`. Mark its freshly allocated owner
   token call and its complete namespace IIFE during creation. Carry proof
   across name, export, and host lowering. Keep the trusted native Source
   entry sealed from caller-editable kernel forms, AST recycling, macros, and
   JSON. A private declaration-head carrier through rewriting is viable.
   Validate the exact surviving top-level owned statements at the writer.
   Track losses, duplicates, and invalid shapes. Avoid inference from names,
   spans, callee identity, or public AST structure alone.
2. Emit one `/* @__PURE__ */` immediately before each authenticated outer
   initializer call. Leave nested operations, projections/ABI reads, host
   support, applied constructors, and user effects alone. Enable only the
   isolated native checked runtime Source package build. Keep ordinary
   builds, raw kernel, implicit run/test, dist, macros/tooling, normal writers,
   and maintained JS/browser behavior conservative. Make the stable
   application receipt identify the available native hint policy.
3. Use real checked source and a genuine macro-produced activated
   declaration as positive controls. Exercise ordinary and shape-alike user
   calls/IIFEs, macro-emitted lookalikes, portable raw kernel and JSON,
   and formatting/reparse or clone/transplant of generated plain IR.
   Check exact positions and counts and retain the protected-host write
   rejection. Exercise generated modules in real Deno to check owner/case
   identity, the argument/call trace and module effects. Compare declaration
   output and replay the existing output-isolation and dist guards. Record
   commands, counts, and limitations at the exact private commit.
4. Independent review must reproduce the placement and forgery controls
   before any bundle-removal experiment. This assignment ends at that gate.
   Run the canonical `make check`. Keep remaining TI rows open. Keep Book
   promotion and any claim of removal for their later gate.

Use the Lykn guidance for fixtures and Rust guidance for changes. Keep
research tooling in Lykn with direct shell/CLI invocation only. No Python
execution or exception. Do not use substitute scripting languages, mocks,
fake CLIs, or a second implementation. Do not modify the Book, run application
bundle-removal experiments, promote, publish, or push.
