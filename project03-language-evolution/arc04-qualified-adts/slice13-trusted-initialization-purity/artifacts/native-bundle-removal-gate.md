# Slice 13 pinned esbuild bundle-removal gate

2026-12-18. **The whole-graph removal gate failed.** Both application
builds produced runnable ESM, and the stable build removed the unused
private initializer calls. Public unused declarations and some exclusive
host reads remain in the consumer bundle. The bundler's top-level TDZ
difference also reproduced on the ordinary control.

## Frozen inputs and commands

- Private native compiler `720c9027ae2a7850c2674b4b505e8bfec07f0d00`.
  Frozen debug CLI SHA-256
  `55774442dc1a26905222e8f1f0338a1e9bd3cb32aa261ca5a277af96fb0af40d`.
- Actual esbuild 0.27.4 darwin-arm64 from the compiler workspace lock and
  package cache. Native executable SHA-256
  `6d728a9e07e92beca9a042b2a35e76185a0a02ab5b4c494c71bdd5e738c22e95`.
  Deno 2.9.6, macOS arm64. The compared command uses ESM, neutral platform,
  tree shaking, minification and metafile emission. Companion readable
  runs use the same settings without minification.
- [Exact Lykn fixtures and reproduction instructions](bundle-removal-fixtures/README.md).
  The matching native opt-in policy and proof are in the
  [previous checkpoint](native-initializer-provenance.md).
- Workspace and optimizer artifacts, actual metafiles, runtime logs, and
  byte comparisons are under the local scratch run `/private/tmp/lykn-s13-bundle-removal.WLcGfYYX`.
  Generated output and caches were outside tracked planning.

## Removal results

All byte counts below are minified application ESM from a real
workspace build. Ordinary and stable entry files were produced from
identical Source. Every row's ordinary and stable bundles executed in
fresh Deno processes and matched their unbundled success traces.

| Entry | Ordinary | Stable | Stable executable graph |
| --- | ---: | ---: | --- |
| Unused public owner, local aliases | 517 B | 517 B | Allocation, namespace, case, ABI projection and host reads retained. |
| Unused public owner, shadowed roots | 582 B | 582 B | Allocation, namespace, case and ABI projection retained. Inlined data module contributes 83 B. |
| Unused private owner, local aliases | 494 B | 88 B | Allocation, namespace and case eliminated. Exclusive `Symbol.for` property read survives. |
| Unused private owner, shadowed roots | 558 B | 154 B | Allocation, namespace and case eliminated. Inlined data module contributes 36 B for the surviving `Symbol.for` and `Number.isNaN` property reads. |
| Live consumer with unused public owners, including one in the live producer | 2,703 B | 2,703 B | Public dead owners survive. The live factory, owner identity and module/argument effects survive. |
| Live consumer with an unused private owner in the same producer | 1,659 B | 1,302 B | Private dead allocation, namespace and case eliminated. Live shared support, factory, owner identity and effects survive. |

Both public-only bundles and the combined public consumer had
byte-identical ordinary and stable minified outputs. In both
private-exclusive lanes, esbuild's `--ignore-annotations` made the same
stable input produce output byte-identical to the ordinary bundle. This
checks the effect of the hints without editing emitted JavaScript.
The shadowed case's metafile has a real positive output contribution
from the inlined helper. There is no residual external data import in
that bundle. The remaining property reads are executable code.

## Retaining edges

The native producer emits each public ABI case export as a top-level
property read. For example, the readable esbuild output contains:

```js
var __lykn_adt_v1_case_AliasSpare_ExclusiveAliasCase = AliasSpare["ExclusiveAliasCase"];
```

The consumer imports the producer for its source effect and never reads
that export. esbuild preserves this property access, which references
the annotated namespace initializer. Case construction inside that
initializer references the owner token, keeping both calls and their
support live. This follows the emitted projection in the private
compiler's `crates/lykn-lang/src/emitter/forms.rs:4312`.

An unused private owner has no public projection. Its two annotated calls
are removed. In the local-alias route, the separate eager capture
`Symbol.for` survives. With shadowed roots, esbuild inlines the fixed
data module and leaves `Symbol.for` plus the otherwise unrequested
`Number.isNaN` read. This follows the ordinary aliases and data module
in `crates/lykn-lang/src/codegen/host_references.rs:97` at the
same compiler pin. The gate requires exclusive support to disappear
as well as the owner. Shared support continues to serve live uses.

## Runtime checks

The combined public consumer logs the side-effect dependency,
both unused producers' explicit effects, the live producer,
the argument exactly once, and `live 7 true true`. The private-shared
consumer logs its side-effect dependency, producer, argument, and
the same identity/value result. Both ordinary and stable builds
preserve the expected alias or case identity checks. The selected
getter witness produces `bind initializer,field,body`,
`return initializer,field` and `caught true initializer,throwing`.
The bad-value factory witness logs `guard-argument` before its
`TypeError`. These success and caught-error traces match between the
unbundled and bundled cases.

The separate forward-alias TDZ witness has a real bundling divergence.
Ordinary and opted native ESM report `tdz ReferenceError 0`. Both
esbuild outputs report `tdz TypeError 0`. The count remains zero
during the failed qualifier read. The later successful call has the
same result and argument trace. The readable bundles from both modes
contain `var Later = Label`, while the native inputs use `const`.
The minified TDZ bundles are byte-identical across build modes, and
the unminified bundles also reproduce the difference. It is a property
of this bundling route independent of the new hints.
Sol independently tested function-local TDZ, which preserved the
`ReferenceError` and zero argument events in all four routes. Its
readable bundle retains the lexical declaration inside the function.

The retained default host observer was re-run in fresh processes.
Under stock intrinsics all three modules load. With the existing
throwing `Array.isArray` accessor, only the shadowed owner records
the eager read and catches the same error. The alias and no-owner
variants still load. This observer is a default control outside the
opt-in host premise.

## Disposition

TI-02 remains open for the public ABI projection and exclusive host
capture graphs. TI-03 retains the newly reproduced bundler TDZ
difference. Existing TI-01, TI-04, TI-05 and LC-06 scope remains open.
A follow-up design must show how the actual pinned bundler can discard
only authenticated ABI projection and exclusive capture effects while
preserving live ABI and host observations. The TDZ binding difference
needs its own compatibility decision before teaching the route.
This checkpoint changed only planning and evidence. No optimizer
substitution, compiler or Book changes, Arc06 selection, push or
promotion. No Python.

## Contributor replay

Luna 6 High used two entry lanes with public unused owners, a live
fielded factory, separately evaluated producers and an explicit
side-effect import. The unshadowed pair was byte-identical at 2,804 B
and the shadowed pair at 2,894 B. Actual unbundled and minified Deno
stdout matched within both routes. The traces include successful
payload/identity checks and bad argument effects before the caught
guard. The public projections and their owner construction remained
in the readable bundles. The workspace, emitted files, metafiles and
runtime evidence are under `luna` in the scratch run above.

## Independent replay

Sol 6.1 High used a separate six-module workspace and separate
function-local TDZ control. Its primary minified app shrank from
5,113 to 2,523 bytes and had identical ordinary and opted traces
across the four unbundled and bundled runs. The public owner still
contributed 994 executable bytes. Three private dead owners disappeared,
including one in the live module. The shadow helper still contributed
36 executable bytes. The function-local TDZ witness matched across
all four routes. These controls independently reproduce the failed
whole-graph criterion. The complete separate receipt is
`sol/independent-result.md` in the scratch run above.

Representative minified ESM hashes:

| Entry | SHA-256 |
| --- | --- |
| Combined public consumer, both modes | `a56de5026593475bb8fef6ea179f8eeb35f42364fd59cc5526a46395e2e82c4d` |
| Private alias, opt-in | `f128542e6db4b8134deafbe6ed8ddda65ecf6a32aa2c5411997dae3012df51f1` |
| Private shadow, opt-in | `af555bfa2c2d49831280f216f920578c41f64b961c70b37a248f531fc5c367c8` |
| Private-shared live consumer, opt-in | `bee38538ada634825e6c686e611ee8f38dea9255ba21eea7f9250919b500d9e4` |

The other hashes are in `coordinator-bundles.sha256` in the scratch run.
