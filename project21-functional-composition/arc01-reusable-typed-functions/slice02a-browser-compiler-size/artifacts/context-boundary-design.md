# Design assessment — runtime context and private prepared units

Design only. Source home is `lang/.worktrees/p21-a01-callbacks`, branch
`codex/p21-a01-callbacks`, rebased S01 `27b34b68` plus the frozen dirty input.
Lead requires the full revalidation green signal before product edits.

## Inspection boundary

surface-type-context.js defines inspectRequest, inspectRequests and
inspectOwnedCase as methods of every returned context. Search found no product
caller of those methods; prepared-unit tests use them extensively. Merely adding
an `inspection: false` condition in the same object factory does not establish
tree-shaking: method implementation remains reachable through that factory.

Use a shared base context constructor plus a full wrapper. The base receives a
trusted local service installer; the full wrapper supplies inspection closures
and a producer serializer, while the bare path supplies neither. Keep private
state inside same-module trusted closures. Do not put raw WeakMaps or service
objects on the returned context. A sealed-state getter must remain live rather
than snapshotting false during construction. Preserve original method property
order by installing the three methods at their original object-literal position.
The existing createSurfaceTypeContext entry remains the full behavior.

Parameterize shared whole-unit and fragment preparation with a context factory.
Ordinary expand/expandExpr use the bare factory directly. Private
prepareExpansionUnit and prepareExprExpansionUnit must still return full
inspection. prepareImportedExpansion and prepareProducerExpansion retain their
existing prepared-unit behavior. Currently ordinary expansion calls the private
wrappers; those calls must be separated or the inspector remains reachable.
Do not add flags or widen caller options. Prepared results, sealing, forged and
foreign handle rejection, snapshots, source occurrences and generated identities
must remain identical.

## Producer serialization

The serialization at surface-type-context.js around line 1713 is used only when
the existing producerBuild hook is truthy. The first assessment flagged that
moving raw facts into collect would change its contract. Lead explicitly keeps
collect(serializedOwner), .prepare and .frozenDefault unchanged.

Instead, the full context wrapper supplies a private serializer closure to the
base. It closes over the same authentic owner/case facts through the trusted
local installer, computes the existing inert record, and the base passes only
that record to the original collect callback. The serializer remains private;
there is no producer-build import on the ordinary path and no raw metadata
capability reaches the collect callback. Keep exact ABI name conversion, field
order, frozen-owner decisions and callback order. Eager v1, documented producer
flags and explicit v2 remain supported. No producer-build.js edit is required.

## Bounded proof

Lead authorizes two experiments: first separate inspection from normal paths,
then hoist only producer serialization into the full wrapper. Measure each
against the exact held input (845,530 raw / 390,074 minified / 115,023 gzip),
preserving superseded attempts and the unchanged 114,688-byte cap. Inspect actual
bundle inclusion; reachability reasoning alone is insufficient. Keep existing
inspection tests unchanged as API witnesses and run producer/frozen/module,
fragment, Public/browser and focused callable suites. If still short after these
two coherent experiments, freeze and regroup. No additional compiler modules,
measurement changes or semantic weakening are authorized.
