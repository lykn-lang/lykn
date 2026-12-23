# S03 handoff · prove the producer before consuming it

Follow the [wire decision](../slice01-interface-contract-and-entry/artifacts/v2-interface-decision.md),
[compatibility table](../slice01-interface-contract-and-entry/artifacts/compatibility.md)
and [browser boundary](browser-entry.md). The private graph readers
describe a declaration. They cannot authenticate an installation.

## Start with one real unit

Use a strict, macro-free, self-contained producer with an explicit
`(exports (type Reading))` and a fielded and zero-field case. Start
with mutable ABI v1 and one selected frozen ABI v2 in separate builds.
Keep assertions checked and stripped as distinct products even when
the byte streams happen to coincide. Include unchanged plain compilation
as a control. Extend to `Receipt<T>` only through the opt-in path, then
a mixed graph and the same declaration installed twice.

* Native `crates/lykn-cli/src/interface_sources.rs` already resolves
  exact local URLs including search and fragment. Its v1 recompilation
  accepts either assertion mode. Preserve that v1 path. Use the selected
  mode for the new path. Reuse the strict compiler in `compile.rs`.
  Keep the internal reader behind a narrow compiler boundary.
* Inspect `classifier/forms.rs`, `analysis/mod.rs`, and
  `emitter/dts.rs` in lykn-lang. Existing classification and profile
  selection forbid generic exports and declaration alias generation
  skips generic owners. Parameter ordering, substitution, export names
  and the actual emitted declaration all need positive evidence.
* Public `packages/lang/expander-core.js` already selects a local
  producer. The current profile forbids public export. Feed sealed
  declaration identity and actual classified export bindings to the
  opt-in build. Keep default options and private profile intact. Use
  `surface-type-context.js` and `classifier.js` for owner and emission
  facts. Exercise the real browser expander without DOM effects.

## Receipt design

Issue evidence only on a successful build. Prefer an opaque in-process
build result and deterministic rebuild on reuse across invocations.
Bind the compiler implementation, strict source, all expansion inputs,
assertion mode, selected declarations and profiles, resolution edges,
actual declaration, JS and export bindings. Require each at consumption.
Start without a persistent trust cache. Refuse unrepresented inputs
before processing dependency code. Never grant trust from a digest,
user-supplied object, TypeScript declaration or matching export prefix.

Alter one input at a time. Include revision, mode with identical output,
profile, source, dependency resolution, alias, JS and declaration bytes.
Check a producer with a visible effect is never executed by verification.
Test unequal installations and a renamed forwarding path to one origin.
Observe shallow freezing, a real failed outer mutation, preserved payload
aliasing and writable v1. Record actual JS property descriptors.
S04 owns imported use, package integration, documentation and cost.
M2 retains all helper-result proof. M3 retains managed compatibility.
