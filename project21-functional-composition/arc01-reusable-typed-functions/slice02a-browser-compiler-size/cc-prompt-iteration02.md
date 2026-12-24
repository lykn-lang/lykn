# S02a — context construction boundary

Lead's full-gate green signal authorizes dispatch now. Same Luna 6 High CC /
Sol 6.1 High CDC; source exclusively
`/Users/oubiwann/lab/lykn/lang/.worktrees/p21-a01-callbacks`, branch
`codex/p21-a01-callbacks`, rebased S01 `27b34b68` plus preserved frozen changes.

Read this prompt and [design assessment](artifacts/context-boundary-design.md)
in full, current complete context constructor and its preparation callers,
producer hook construction, and applicable tests before edits. Retain the
[original prompt](cc-prompt.md) authority and all API/identity/diagnostic/effect,
mirror, cache and tooling contracts. Give a concise source-cited readback.

Lead's frozen rebased input passed 2,450 Rust tests, 1,972 suite tests with
121 steps, 501 docs and unchanged 380 observations; 115,023 gzip reproduced.
The accepted freshness repair is now in the source base. After compiler edits,
use explicit `make refresh-embedded-compiler`, then compare the complete
canonical/embedded trees before staging/building. Do not bypass parity or rely
on just a two-file comparison. Coordinate any rebuilt native binary with lead.

Scope is expander-core.js, surface-type-context.js, their exact tracked embedded
mirrors, and directly relevant tests only. No producer-build.js or other module
edit, new public API, default behavior, metric, measurement, cap or syntax change.

1. Share preparation with a bare versus full context factory. Ordinary
   expand/expandExpr must not reach private inspection implementation. Existing
   createSurfaceTypeContext, prepareExpansionUnit, prepareExprExpansionUnit,
   prepareImportedExpansion and prepareProducerExpansion preserve their complete
   private APIs. Keep inspector identity, sealing, frozen snapshots, source
   metadata and observable method order. Do not expose raw WeakMaps outside
   trusted local closures or add caller flags. Measure and test this experiment.
2. Hoist only producer record serialization into the full context wrapper, which
   supplies a private serializer to the base factory. Preserve exactly
   collect(serializedOwner), its .prepare/.frozenDefault and record/ABI/field
   order. prepareProducerExpansion selects the full factory; ordinary paths
   select bare. No producer import on the default path. Eager v1, every documented
   producer flag and explicit v2 still work. Measure and test this experiment.

These are the only two authorized experiments. Preserve coherent readable
reductions; if short, freeze and regroup. No further trial or scope expansion.
Exact held source hashes are in artifacts/cdc-observations.md. Held measurement
845,530 raw / 390,074 minified / 115,023 gzip bytes leaves 335 bytes over cap.
Earlier 115,009 and per-step 115,037 attributions are superseded/incomplete;
preserve their history. Hash all changed inputs around each sequential measure:

```text
PATH="/private/tmp/lykn-a14-s03-restart.vAXSkAAR:$PATH" make bundle-size-check
```

Inspect actual bundle inclusion for inspector/serializer omission on the normal
path, and retention in opt-in prepared/producer routes; source search alone is
not proof. Keep the existing size script and measurement unchanged. Any new
inspection helper must be Lykn; if a separate bundle inspection cannot match
the measured inputs, report that gap rather than claim equivalence.

Run unchanged surface-type-context and private prepared-unit tests, relevant
producer/frozen/import/module/fragment controls, and the 108 focused callable /
classifier tests. Inspect generated forms and diagnostic/order behavior. Copy
edited compiler files to their tracked mirrors and cmp, stage with bin/lykn
build, and coordinate any matching CLI replacement with lead. Macro-sensitive
replay needs the accepted freshness binary or isolated absolute cache with
post-execution comparisons. Lead owns final full gates, pinning and Git.

All newly authored helper/script/orchestration/validator/evidence/JSON/command
logic must be Lykn. No Python execution, Ruby, Fennel, handwritten JavaScript or
Node tooling, or shell logic. Product compiler/test JavaScript is allowed.
Native CLI and simple filesystem lifecycle only. No Git mutation, make clean,
Book, native semantics, lesson, other-slice or release work. Preserve failed
attempts and the five correction-cycle bound; size experiments are not bugs.
Record exact changes, hashes, counts, bundle inspection and remaining gaps in
artifacts/cc-execution.md; stop at proposed done or the two-experiment boundary.

## Lead-supplied exact bundle inspection

Lead verified `target/p21-lead/inspect-bytes.lykn` and its generated
`inspect-bytes.js` in this source worktree. Read/copy those files; never edit
target/p21-lead. Concatenate the **unmodified** scripts/bundle-size.js followed
by that generated fragment into ignored scratch, then run:

```text
env -u BASELINE_GZIPPED /private/tmp/lykn-a14-s03-restart.vAXSkAAR/deno run -A --frozen --config project.json <scratch-script> <scratch-output-prefix>
```

This writes the exact raw/min/gzip buffers from the original measurement.
Require matching official counts before inspecting inclusion. Lead's held
snapshot matches 845,530 / 390,074 / 115,023; inspectRequests/inspectOwnedCase
and producer record construction are present. Preserve before/after bundles,
inspect the named implementations/serialization and compare counts. The actual
pinned gate remains untouched. This is a diagnostic route, not a replacement
gate or permission to author JavaScript tooling.
