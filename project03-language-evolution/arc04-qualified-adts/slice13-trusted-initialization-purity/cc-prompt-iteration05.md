# Iteration 05 — Removable native host captures and fixed shadow helper

Operator approved the host checkpoint on 2026-12-19. Use Autonomous Mode
with Sol 6.1 High coordination and independent review and Luna 6 High
implementation. Start from native `320c27c04a3eae26748bf3d7e44e9e7b41476860` on
`codex/s13-trusted-initialization-purity`. The approved
[host design](artifacts/removal-repair-proposal.md) and verified
[public case checkpoint](artifacts/native-public-case-projections.md)
define this scope.

1. Thread the private native checked runtime build policy into
   `emitter/mod.rs::emit_kernel` and `codegen/host_references.rs::lower_forms`
   before the owned `HostReference` requests are consumed. Derive a finite
   slot and alias census from private lowering. Preserve eager evaluation,
   exact generated alias bindings, and one capture per needed local slot.
   For example, emit `const alias = /* @__PURE__ */ (() => Symbol.for)();`
   through the actual native writer after validating the exact owned capture.
   The read is inside the call. The result is the builtin value.
2. For shadowed roots, select one separate fixed stable-only `data:` URI
   through private lowering. Use the same ordered nine ESM named exports,
   each an eager independently annotated static slot lookup. Preserve
   the existing named-import selection and source order. Keep ordinary
   local captures and the default helper bytes. Keep current ownership,
   ABI, macro, raw/JSON, JS/browser, TDZ and `Reflect.apply` behavior.
   No generic purity promise, source-supplied authority, new loader or
   alternate helper representation. Preserve live shared alias identity.
3. Pin genuine esbuild 0.27.4 and Deno 2.9.6. Use the frozen dead public
   alias/shadow, mixed live and private controls. Extend with real
   shadowed shared support used by a live factory and a separate guard,
   and an observable exclusive slot in the same lane. Validate exact
   local shape, decoded fixed URI and hash, named import maps and
   anti-forgery. Inspect readable and minified ESM and actual metafiles.
   The exclusive lanes must have no residual reads or external helper
   edge, and the dead fixed helper must have no executable contribution.
   Live shared captures, constructor/factory/case/nominal identity,
   effects, guards and argument order must survive. Run the previous
   default host observers and protected-write rejection. Keep the separate
   TDZ item at its existing result. Report an adverse graph honestly.
4. Run focused genuine Rust and Deno tests, Clippy and canonical
   `make check`. Independently replay the frozen candidate. Hold Book
   changes, Arc06 comparison, promotion and publication.

Use Lykn for authored research logic and genuine direct CLI invocation.
No Python, substitute scripting, fake harnesses, or edits to generated JS.
Commit only assigned compiler files locally with both contiguous trailers.
