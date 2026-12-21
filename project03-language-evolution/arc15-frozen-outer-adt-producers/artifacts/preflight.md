# F1 writable producer release preflight

2026-12-21. GitHub and the clean worktrees agree on compiler
`c11e41bf88dc3ad737304cb107819621aca9a437` on `release/0.6.x` and Book
`60da4c0a275446f087259f9fd9a839067c890d35` on `main`. The local
[L3 plan](../../arc14-applied-adt-matching/arc-plan.md) was committed as
`d0780643` with F1 as its entry requirement.

## Actual outputs

Run native `lykn check` and compile each fixture with and without
`--strip-assertions`. Compile the same source through the real
[staged Public and browser driver](../../arc13-local-parametric-construction/artifacts/replay/compile-public.lykn)
using the staged packages from the exact accepted compiler pin. Execute the
four emitted products with Deno 2.9.6. The [L3 preflight](../../arc14-applied-adt-matching/artifacts/preflight.md)
records the hashes for the same compiler and stage. Native check and all
four executable routes passed for the qualified and flat probes.

| Observed property of v1 `Reading:Recorded` | Result on all four emitted routes |
| --- | --- |
| Outer case | Extensible, `Object.isFrozen` returns false |
| `measurement` | Writable, enumerable, configurable own data property |
| `tag` | Non-writable, enumerable, non-configurable own data property |
| Hidden owner brand | Non-writable, non-enumerable, non-configurable own data property |
| `Reading:Missing` | Freeze already in effect. Repeated reads return the same singleton |
| Update `shared.grams` | `Reflect.set` succeeds and the same object reports 17 |
| Replace `recorded.measurement` | `Reflect.set` succeeds and the field takes a different reference |
| Add an own field | `Reflect.set` succeeds |

Native emitted declarations include the v1 owner and case bindings.
`tag` and the brand are readonly, and `measurement` is writable.
The legacy flat `(Recorded 0)` control reported `false true 17` for frozen
status, the success of `Reflect:set`, and the final field. These are
baseline controls. Candidate descriptor and source-diagnostic evidence
will come from the implementation using the actual v2 producer build.

Independent Public and browser execution also confirmed a writable
`Option:Some` field, a frozen `Option:None` shared across two static
applications, and distinct tokens for two defining owners. The native
preflight independently ran an admitted generic construction through
checked, stripped, and real `lykn build` output. The generic-only package
emitted JavaScript without a generic declaration interface.

```lisp
(type Reading (Recorded :object measurement) Missing)
(exports (type Reading))

(bind shared (obj :grams 0))
(bind recorded (Reading:Recorded shared))
(bind field (Object:get-own-property-descriptor recorded "measurement"))
(bind tag (Object:get-own-property-descriptor recorded "tag"))
(bind key (get (Object:get-own-property-symbols recorded) 0))
(bind brand (Object:get-own-property-descriptor recorded key))
(console:log "outer" (Object:is-frozen recorded) (Object:is-extensible recorded))
(console:log "field" field:writable field:enumerable field:configurable)
(console:log "tag" tag:writable tag:enumerable tag:configurable)
(console:log "brand" brand:writable brand:enumerable brand:configurable)
(console:log "singleton" (Object:is-frozen Reading:Missing) (= Reading:Missing Reading:Missing))
(console:log "shared" (= shared recorded:measurement) (Reflect:set shared "grams" 17) shared:grams)
(console:log "replace" (Reflect:set recorded "measurement" (obj :grams 23))
  (= shared recorded:measurement))
(console:log "extension" (Reflect:set recorded "source" "scale"))
```

## Where to attach the profile

Native `emitter/forms.rs` defines the fields in `emit_active_local_type`
and freezes the completed namespace and singleton with compiler-owned
host references. Public `packages/lang/classifier.js` has a corresponding
`emitNominalNamespace` path. Its factory calls `makeInstance` with the
current writable behavior. Both already use captured `Object.freeze`
support. Reuse this owner emission path for a selected profile and ensure
the actual assignment and descriptor output agrees across compilers.

Current local nominal activation uses qualified references and explicit
exports. Add the candidate profile choice at the defining declaration
before using that activation information. Native JS emission,
`emitter/dts.rs`, analyzer collision checks, and Public
`surface-type-context.js` all encode v1 export names. A v2 export slice
must compose all of those paths and check the actual loader bindings.

The release CLI and convenience compiler APIs expose mode selection for
strictness and assertions. A producer profile requires new plumbing at
the build/compile input. Adding optional manifest metadata alone would
leave old readers free to ignore it. Keep artifacts isolated until the
[compatibility matrix](../../../project11-adt-research/arc03-parametric-type-contract/slice04-integration-and-staged-delivery/artifacts/consumer-matrix.md)
is exercised at the actual package boundary.

The unchanged browser recipe measured 95,848 gzip bytes locally, leaving
2,456 bytes under the temporary 96 KiB cap. The same pin measured
95,844 bytes in hosted CI. Candidate bundle and factory overhead are open.
