# Slice 13 stable-host application build proposal

2026-12-18. Approved for native-first execution. The operator selected
protected-host v2 as the default and approved an opt-in build
mode. The [host-support proof](host-support-proof.md) remains the
behavioral reference. This proposal uses the promoted compiler
`89b1ad72f16d4d7a0e18a15e3bc55c9924ff862b` and private Book lesson
`6f62fa6fa2abd83c4192a1c37d831aa9a27f48c3`. Sol 6.1 High coordinates
and independently verifies with Luna 6 High contributing execution
after approval. Use Lykn and Deno for fixtures, with no Python or Node.
Promotion remains held.

## Recommended first production route

```sh
lykn build --with-stable-intrinsics
```

This command selects a strict Source application build. The help wording
uses `Assume` because the target application's owner is asserting a
deployment condition. Retain the protected-host v2 write diagnostics
in both modes, and preserve runtime assertions, ABI, module exports and
declaration files. The opt-in changes only eligible compiler-owned
declaration and support emission for downstream optimization. A consumer
bundle with unused ADT initialization is the delivered use case.

V1 is one deliberate CLI invocation. The mode reaches runtime workspace
members' strict `.lykn` output through a per-build policy value. The
default policies continue to govern `.lyk`, JavaScript inputs, macros
and tooling. Reject an explicit combination with `build --browser`,
`build --dist` or `build --npm` before output writes. Standalone
`compile`, implicit builds from `run` and `test`, plugin execution
and ordinary `dist` and `publish` continue on their existing routes.
Source forms, project configuration and environment variables carry
no opt-in authority.

Approve this as a native application-build increment. Public
`lykn(source)`, browser compile and runtime APIs, and cold embedded
compile retain conservative output. Their actual behavior remains in
the acceptance matrix. Public optimized emission needs a real
build-time caller and a separate decision on its explicit entry point.
The first qualified runtime is the pinned esbuild consumer executing
ESM in Deno. A future optimized browser deployment claim needs
its own real ESM loader and policy check.
Preserve the wider Slice 13 writer and composition obligations when
accepting the native route. A partial delivery must keep unresolved
routes visible in the [ledger](../ledger.md).

## What the deployment must guarantee

- **The actual standard intrinsics and their behavior.** The relevant
  realm supplies the genuine JavaScript builtins used by emitted ADT
  declaration and support emission. Freeze the v1 set at the nine
  captures already used by the shadow helper. They are `Symbol`, `Symbol.for`,
  `Object.freeze`, `Object.defineProperties`, `Number.isNaN`,
  `Array.isArray`, `Promise`, `TypeError`, and `Error`.
  The corresponding global roots, including `Object`, `Number`
  and `Array`, must resolve through ordinary data properties to
  those intrinsic objects, with standard lookup and behavior.
  A stable replacement function, proxy or accessor still fails the
  premise. Any wider required host set needs another approval.
- **The entire relevant evaluation window.** The condition holds before
  dependent modules and generated support begin evaluation and through
  evaluated captures and uses in the optimized graph, including lazy
  imports and any preload. Intervening dependencies, shims or embedding
  code must preserve those values and access behavior. This is about the
  deployment realm and graph, independently of which compiler emitted a
  dependency. Preserve a real dependency's module effects.
- **The actual module loader.** The target execution route can resolve and
  evaluate the emitted ESM and any existing generated `data:` edges.
  The fixed shadowing fallback currently evaluates nine captures. Any
  optimization of that graph owes a proof for the full affected set,
  including unrequested captures and a loader that permits evaluation.
  Otherwise retain the fallback and report the remaining gate. A stable
  selected builtin alone cannot justify removing the import.
- **Owned evaluation only.** Each proven call receives compiler-built
  arguments with known effects. User getters, proxies, property coercion,
  constructor applications, assertions, module body effects, and the
  actual qualifier and TDZ order remain outside that proof.

The CLI communicates the premise at opt-in and records which mode produced
the output. A build process cannot certify the future browser or Deno
realm. Existing write diagnostics still run, and a known violation uses
the existing error path. Runtime introspection, stringifying a builtin,
freezing the host, or accepting a config marker would provide a different
contract. Keep the default available for hosts that interpose on these
operations.

## Build and artifact boundaries

Proposed output is a separate generated tree under
`target/lykn/app-build/stable-host-v1/<generation>/packages/<member>/`.
Each successful build reports the path and mode of its completed
generation. An application bundler explicitly chooses
an entry from that tree. Relative owned imports use the existing
source inventory and source-to-JavaScript resolution. Start with a
real relative application graph. A configured alias may deliberately
resolve to an ordinary dependency built in the standard tree, in which
case its output stays conservative and its evaluation is still subject
to the application's host premise. Document the actual chosen entry
and resolution. Avoid silently interpreting the standard workspace
import map as an optimized graph or changing its role for ordinary
builds. If a real use case needs optimized cross-member aliases,
scope that resolution and verify it on the real loader.

- `main.rs::cmd_build` dispatches the browser and staging combinations
  before ordinary workspace compilation.
  `dist.rs::build_project` writes `target/lykn/build/<member>`.
  `compile_lykn_sources` has its own expand/analyze/emit/writer path and
  does not use standalone `cmd_compile`. This is the native integration
  boundary. Keep a typed per-invocation policy and explicit default
  wrapper for existing callers.
- Ordinary runtime/tooling staging recompiles before packaging, while
  `stage_macro_module` can copy existing normal-build JavaScript
  without recompiling. `publish --no-build` validates the existence
  of declared files in the staging tree without proving their policy.
  Keeping this output outside both standard trees protects those
  actual routes. This boundary concerns the compiler's normal artifact
  flows. Deliberately placing application output in a package by hand
  is outside it.
- Current `compile_lykn_sources` always re-reads, expands and emits.
  `needs_compile` and emitted byte comparison determine when to write.
  The existing `.build-stamp` is a staging timestamp. Build into a
  fresh generated directory, finalize it only after the complete
  build and validation succeed, and report that finalized path.
  Keep a previous successful generation identifiable by its own path.
  A failed generation must not reach an advertised successful path.
  Its files cannot overwrite a completed generation or inherit its
  completion record. This needs no manifest-aware bundler. The
  completion metadata records build and policy, not runtime state.
  Verify removal of an owned source is reflected in the next complete
  generation, and that late failure leaves the old app and ordinary
  build trees intact. Generated directories remain under `target/`.
- Keep compiler proof out of public `SExpr`, mutable Public expansion
  results, arbitrary kernel input and portable kernel JSON. Carry a
  private, producer-owned request tied to the exact initializer payload
  and support through rewrites into the actual writer. A copied callee,
  reconstructed syntax or an object key never grants authority.
  Place the private constructor inside the compiler. Use a narrow
  workspace-facing whole-source entry to cross the Rust crate boundary.
  Keep the ordinary raw writers outside that entry. Verify the
  representation and its reconstruction rules in the first gate.
  The native build can call the embedded JavaScript macro expander
  before analysis. The macro subprocess and its JSON transport
  carry ordinary syntax, with no build policy. The protected
  `Reflect.apply` invocation helper also keeps its per-call behavior.

## Proposed implementation gates

1. **Prove entry and isolation.** Build a real tiny application with a
   provider and consumer. Verify mode routing, output paths and import
   resolution before adding any writer hint. Show normal and opt-in
   builds can coexist without implicit reuse through `run`, `test`,
   macros, dist or publish. Verify the incompatible flags, stale inputs
   and late failure on the real build pipeline. Keep the native output
   policy distinct from compiler/browser bundle configuration.
2. **Gain precise writer authority.** Attach proof only to an activated
   analyzed declaration. Preserve exact ownership through native
   emission and host lowering. Cover token allocation, namespace
   construction, singleton case creation, factory definition, and
   compiler-generated ABI projections only where their dependencies are
   proven. Prove factory definition separately from invocation.
   Scope a genuine macro-produced declaration as a positive and a
   lookalike kernel, forged JSON, source marker, mutable tree, cloned
   node and transplanted head as negatives. Let the real writer emit
   hints; keep all call arguments and initialization order required by
   the contract. An isolated expression hint is an intermediate
   checkpoint. Slice 13 needs the complete graph proof.
3. **Prove removal and retention in real output.** Use frozen separate
   producers for the unused public owner, a retained fielded factory,
   a shared host-support operation, and a genuine side-effect import.
   Evaluate compile output unbundled and bundle an application in the
   supported standard realm with the pinned real esbuild. Trace the
   complete output and metafile. Check the unused namespace, token,
   cases, public case projections and exclusive support disappear from
   the consumer bundle while retained support, effects and runtime ABI
   remain. Run both unshadowed and actual shadow/fallback lanes. Check
   selected getter reads, TDZ-before-argument ordering, argument and
   guard throws, module order, and nominal identity in a fresh process.
   Keep the counterexamples from the host proof as **default** controls.
   The assumption excludes those host wrappers in the optimized lane.
   An orphan import or unresolved eager read remains a real finding.
   This is one layout acceptance test; Arc06's frozen L1/L2 comparison
   and selection retain their own approval.
4. **Prove compatibility and teach the published route.** Re-run real
   `make check`, the unchanged 90 KiB official browser compiler gate,
   workspace build/dist, direct and installed root/subpath JS and strict
   TypeScript, actual default browser IIFE compile, Public route, native
   checked and stripped controls, cold embedded, and the maintained
   writer consuming native kernel JSON. Use isolated app/default builds
   and ordinary macro staging to detect optimized artifact leakage.
   Verify default output on the frozen fixtures against the release.
   A Book checkpoint and a native build alone do not close remaining
   Public opt-in, support or composition obligations.

## Paired Book and CLI guide

Keep the verified Chapter 33 §4 and Chapter 16 §6 default example.
Add a short Chapter 34 §5 production example for the actual opt-in
command, its application output path, and the host condition at module
evaluation. Use the same recognizable provider and consumer so the
reader can see an unused declaration disappear while the module and
argument effects remain audible in the trace. State which tool performed
removal. Use an EPUB-safe chapter-page link from Chapter 33, and put the
command restrictions in the CLI guide. Verify the exact example with
the real builder and bundler, changed-page fences, configured HTML and
EPUB. Teach the result reached by the approved implementation.

The operator approved the flag, separate application output and
native-first scope. Start with application output isolation in
[the first native increment](../cc-prompt-iteration01.md).
Purity-hint emission, Public opt-in, and promotion retain their
respective gates.
