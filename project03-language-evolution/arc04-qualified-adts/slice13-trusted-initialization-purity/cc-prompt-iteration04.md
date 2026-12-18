# Iteration 04 — Removable native public ADT case projections

Operator approved the first checkpoint in the
[repair proposal](artifacts/removal-repair-proposal.md) on 2026-12-18.
Use Autonomous Mode with Sol 6.1 High coordination and independent
review and Luna 6 High implementation. Work from
`720c9027ae2a7850c2674b4b505e8bfec07f0d00` on the private
`codex/s13-trusted-initialization-purity` branch. Hold promotion.

1. In `emitter/forms.rs::emit_active_local_type`, preserve existing case
   and namespace bindings and order. In the opted native checked runtime
   lane, give each compiler-generated public ABI case projection its own
   typed authority by source owner ordinal and case occurrence. Bring the
   corresponding expected public cases from the analyzed declaration
   through `emitter/mod.rs::emit_stable_host_module_js`. Extend the existing
   private role transport and validation rather than creating a public
   control. Emit exactly an annotated zero-argument IIFE around the
   existing `Owner["LiteralCase"]` read. It returns the existing value
   immediately at the original declaration site.
2. In `codegen/mod.rs::validate_native_initializer_provenance` validate
   exact order, role and per-case coverage, post-rewrite owned namespace
   binding, literal key, projection destination, and a single exact read
   inside the zero-argument call. Reject missing, repeated, swapped,
   misplaced and malformed marks. The emitted binding and literal names
   are checks against private expectations. They never mint authority.
   Keep ordinary native emission, raw kernel, JSON, macro transport,
   user property reads/calls, host support, public JS/browser and DTS
   behavior unchanged. Preserve ABI and the original exported identities.
3. Run focused genuine tests including direct and macro-created owners,
   multiple same-case-spelled owners, hygienic renaming, singleton and
   fielded cases, and clone/transplant/forgery and validator negatives.
   Prove actual live ESM export, namespace, case-only, token and re-export
   consumers against matching DTS and runtime descriptors, once-only
   argument evaluation and guard effects. Reuse repo fixtures and normal
   CLI paths. Run focused Clippy then the canonical `make check`.
4. On the frozen candidate, use real esbuild 0.27.4 and Deno 2.9.6 to
   repeat the [public alias and shadow removal lanes](artifacts/bundle-removal-fixtures/README.md)
   and a live/shared case. Inspect emitted JS, readable output and
   minified output, metafile contributions, runtime traces, and the
   ignore-annotations diagnostic. A pass removes all unused public
   owner allocation, namespace, case factory/singleton and ABI reads.
   Report separately which exclusive host captures remain. Keep the
   existing [separate TDZ item](../../../backlog/discoveries.md#d-2612-estz--esbuild-changes-the-top-level-forward-alias-tdz-error)
   and compare its original and candidate behavior without changing it.

Own the native compiler and focused regression changes in the existing
private worktree. Preserve unrelated edits and use both contiguous Git
co-author trailers without changing the user's identity. Local commits
only. This increment ends at the public-case checkpoint. Host capture
implementation, the paired Book increment, Arc06 selection and release
actions are outside it. Use Lykn for authored fixture and research
tooling and native shell for direct invocation. Strictly no Python,
substitute scripting, generated-output edits, mock/fake harnesses, push
or promotion.
