# Slice 13 proposal for removable public case exports and host captures

2026-12-18. **Proposed for operator review.** Source baseline
`720c9027ae2a7850c2674b4b505e8bfec07f0d00` on private branch
`codex/s13-trusted-initialization-purity`. The [failed application
gate](native-bundle-removal-gate.md) and [approved host premise](stable-host-build-proposal.md)
are the controls. Scope is the native checked runtime-package
`lykn build --with-stable-intrinsics` generation. Sol 6.1 High coordinates
and independently verifies. Luna 6 High implements only after approval.
Hold promotion.

## 1. Keep public case exports and make their reads removable

Keep the same public owner, token and case export bindings, names, case
identity, descriptors, and DTS. In `emitter/forms.rs::emit_active_local_type`,
produce a private request for each exact compiler-generated case export
projection. At its existing location immediately after owner initialization,
the opted writer would emit a zero-argument, annotated call enclosing that
one property read. The first checkpoint verifies this exact shape.

```js
const __lykn_adt_v1_case_Outcome_Accepted =
  /* @__PURE__ */ (() => Outcome["Accepted"])();
```

The receiver is the exact already initialized compiler-owned namespace.
The key is the exact normalized literal case from that owner. Both go in
the body of the call. The property is an own data property on the freshly
frozen namespace. No application code can intervene between constructing
the owner and these projections. Preserve the existing declaration group,
source order, export shape, field checks and source qualifier timing.

Extend the existing closed provenance path through name and host lowering
using owner source ordinal and exact case occurrence. Validate actual
post-rewrite binding identity, the exact expected literal, the projection
target, order, one-to-one coverage, and the zero-argument call at the
real writer. Reject wrong owner or case, computed keys, nested or orphaned
marks, duplicate/missing projections and transplanted syntax. A user
projection or lookalike name cannot mint this request. Keep the existing
owner-token and namespace roles. Keep authorization private to the
verified whole-Source route. Raw AST, JSON and macro transport carry syntax.

This approach retains the current construction site and ABI. Lifting each
case into a separate top-level binding would require a larger proof for
initialization order, owner identity, fielded factory scope, and observable
function names. Make that a separate design choice if the smaller shape
cannot pass. esbuild accepts purity hints on call expressions, which is why
the proposal wraps the specific owned read. The pinned 0.27.4 replay will
measure this shape. [esbuild tree shaking guide](https://esbuild.github.io/api/#tree-shaking-and-side-effects)

## 2. Keep eager host capture and make each capture removable

In `codegen/host_references.rs`, thread the sealed native build policy into
the existing selection and lowering. In the local-alias lane, preserve each
needed compiler-owned snapshot's existing binding and position. Make the
complete slot read an individually annotated zero-argument call. For
example, an alias would initialize with
`/* @__PURE__ */ (() => Symbol.for)()`. The call returns the genuine
intrinsic value at the existing evaluation point. A shared live reference
continues to point to the same alias. Derive slot identity from the existing
private `HostReference` request and lowering. Limit eligible snapshots to the
nine approved slots and exact ordinary static reads. Owner tokens are
allocated in their original producer.

Give the support lane its own finite expected-slot census, keyed by the
lowering plan. A live and dead user of one slot share one declared alias.
Validate exact generated snapshot shape, slot binding and count before
writing. Native Source has already consumed these requests by the final
writer, so the opted policy must act at `host_references::lower_forms`
while the identities are available.

For shadowed roots, try a separate, fixed stable-only `data:` helper first.
Keep the current helper's nine static export names and order, with one
annotated eager read per export. Use the existing shadow detection and
imported slot selection. Generate the helper from the closed slot set.
A fixed URI gives opted producers the same helper specifier and can be
tested against the same-layout baseline. Its unbundled snapshots remain
eager. Bundled acceptance requires esbuild to remove each unused read,
including unrequested slots, and remove the helper's executable
contribution when none of its exports is live. If these gates reject the
fixed helper, bring back the evidence before selecting a requested-set
helper, per-slot helpers or a different route.

Keep the ordinary protected-host v2 eager aliases and byte-identical
`data:` helper on their current routes. Source and foreign property reads,
constructor applications, argument evaluation, user namespace traversal,
`Reflect.apply` support, and dependency effects retain their existing
policy. The stable assumption remains genuine approved builtins on normal
data properties throughout the evaluation window, with an ESM loader able
to resolve the generated module. The proposed compiler experiment uses the
existing flag, loader and bundling recipe.

## Execution gates after approval

1. **Public projections only.** Freeze and measure one small compiler
   increment, retaining the existing host captures as controls. Verify
   exact owned hint sites, anti-forgery, and unbundled identity and descriptor
   equality. The pinned esbuild public dead-owner fixtures must drop
   projection, namespace, token, singleton and factory code. Record residual
   host captures at this checkpoint. Check consumers importing just a case,
   just the namespace or token, both namespace and case, or neither. Exercise
   direct and macro-produced owners, public re-exports, name rewriting,
   multiple owners and both singleton and fielded cases.
2. **Host snapshots and composition.** On the accepted first increment,
   enable the local and shadow snapshot paths in a second checkpoint.
   Verify exact emitted aliases, decoded fixed helper and its hash, named
   import mappings, and hygienic names under shadowing. Recheck the
   anti-forgery boundary. Add a shadowed
   shared case where a live factory and runtime check genuinely share one
   slot and a different exclusive slot is demonstrably absent. The
   `Symbol.for` read in the private alias probe and both `Symbol.for` and
   `Number.isNaN` in the exclusive shadow probe must disappear. Prove zero
   executable helper contribution and no residual external edge in the
   wholly dead lane. Check live factory capture and exact guarded effect
   and identity traces. Keep real module effects. Run the default host
   observers, including real getter effects and protected write rejections.
3. **Independent acceptance of the pair.** Pin 0.27.4 and the same actual
   Deno route. Use the [frozen fixtures](bundle-removal-fixtures/README.md)
   and new positive and adversarial controls with both ordinary and opted
   native output. Inspect actual hints, readable output, minified bytes,
   metafile contributions and Deno traces. Retain the ignore-annotations
   diagnostic control and test that a user getter or source lookalike still
   runs. Verify direct and installed JS and strict TypeScript root/subpath
   consumers, unbundled ABI/DTS, ordinary build/dist, checked/stripped,
   implicit run/test, macro/tooling, maintained Public/browser/JSON
   compatibility, canonical `make check`, and the unchanged official
   90 KiB browser compiler gate before a release handoff. A remaining
   owned initializer, exclusive read, external helper, or unexplained
   effect difference holds this increment at the failing checkpoint.

[Standalone TDZ discovery D-2612-ESTZ](../../../../backlog/discoveries.md#d-2612-estz--esbuild-changes-the-top-level-forward-alias-tdz-error)
retains the separately observed esbuild behavior and TI-03 compatibility
decision. Keep the witness during verification and record any new behavior.
A TDZ workaround requires its own plan. TI-02 and LC-06 require actual
whole-graph removal in the accepted fixture matrix. TI-03 retains the
deployment decision independently. Arc06's comparison retains its
separate scope.

The paired Lykn Book work follows measured behavior. Keep the existing
verified Book example during these checkpoints. After the removal gate
and a separate decision about TDZ on the supported bundling route, verify
the Chapter 33 §4 and Chapter 34 §5 examples and the Chapter 16 §6 cross-link,
with real producer/consumer and HTML/EPUB checks. Book changes await those
results. No Python execution or substitute research tooling.
