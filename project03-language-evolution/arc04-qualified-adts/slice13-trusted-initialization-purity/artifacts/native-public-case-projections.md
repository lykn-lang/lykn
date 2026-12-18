# Slice 13 native public ADT case projection checkpoint

2026-12-18. The [approved first repair checkpoint](../cc-prompt-iteration04.md)
passed on private source `320c27c04a3eae26748bf3d7e44e9e7b41476860`, tree
`21ef6d22d45e54bad5128a14ce169bb0910ab4ad`, based on `720c9027`.
The implementation was by Luna 6 High. Sol 6.1 High independently
reviewed the boundary and replayed the pinned native bundling cases.

## Emission and ownership

For the native runtime `--with-stable-intrinsics` generation, each
eligible public case projection has private provenance linking source
owner ordinal and exact case occurrence to the analyzed declaration.
Name rewriting continues to see the original literal member access.
The writer checks ordered, adjacent coverage after the matching
namespace, the exact keys and rewritten receiver, and one export
mapping for each expected public ABI case. It emits the same local
and exported bindings with the exact read inside an annotated
zero-argument call. For one deliberately renamed owner, the writer
emitted:

```js
const __lykn_adt_v1_case_mixedOwner_UniqueCase = /* @__PURE__ */ (() => mixedOwner__lyknName0["UniqueCase"])();
```

Focused validator tests cover missing, duplicate, wrong-owner, wrong-key,
wrong-occurrence, swapped, misplaced, nested and wrong/duplicate export
mappings. The real macro integration exercises three case projections
alongside the four existing initializer hints. Plain native kernel JSON
remains byte-identical on the exact renamed-owner fixture. A Lykn
harness attached forged projection metadata to that real JSON, cloned
and transplanted its public declaration head, and ran it through the
maintained reader/writer. It emitted zero hints and executed the
transplanted user effect. A genuine user IIFE and getter within an opted
Source module also stayed unhinted and executed.

## Pinned application replay

Real esbuild 0.27.4, native binary SHA-256
`6d728a9e07e92beca9a042b2a35e76185a0a02ab5b4c494c71bdd5e738c22e95`,
and Deno 2.9.6 on macOS arm64. Debug Lykn SHA-256
`57cef69008d3096913b652d30103b4fcd16c39cd4273abb877bdde09e5613347`.
Use the [frozen workspace fixtures](bundle-removal-fixtures/README.md)
and the same neutral ESM tree-shaking, minified and readable recipes
as the [previous gate](native-bundle-removal-gate.md). The measured
baseline and candidate both use the opt-in native build. Ordinary
builds and dist are the compatibility controls.

| Application entry | Before | After |
| --- | ---: | ---: |
| Unused public owner, local aliases | 517 B | 88 B |
| Unused public owner, shadowed roots | 582 B | 154 B |
| Live consumer with unused public owners | 2,703 B | 1,449 B |

Readable output and metafiles show the unused public projections,
token allocations, namespaces and cases gone. The first two resulting
minified files are byte-identical to their corresponding existing
private-owner controls. The public-only cases return to their
original 517 and 582 bytes with `--ignore-annotations`, which
restores both case sentinels. The producer, explicit dependency,
argument and consumer effects executed in the same order.

The supplementary live ABI workspace exercises actual case-only,
namespace-only, token-only, and namespace-plus-case consumers,
including re-exports, literal fielded and singleton cases, two owners
with the same case names and a genuine macro-generated owner. All
case/factory, singleton, captured token and distinct-owner identity
comparisons pass. Payloads and namespace descriptors match unbundled
output and minified Deno execution. The token-only bundle retained
the requested token and dropped its namespace and case construction.
Ordinary JS/DTS and dist bytes matched the frozen baseline where
compared. A caught factory TypeError and the getter checks preserve
their exact effect traces.

The host alias and shadow data-module lanes are still in their existing
policy. The local dead lane retains `Symbol.for`. The shadow dead lane
retains `Symbol.for` and `Number.isNaN`, with a 36-byte executable
contribution from the inlined helper. This remains the next TI-02 and
LC-06 gate. The existing
[TDZ compatibility item](../../../../backlog/discoveries.md#d-2612-estz--esbuild-changes-the-top-level-forward-alias-tdz-error)
was replayed as a regression control. Its pinned bundles and traces
are unchanged.

## Validation

The focused native exact-provenance, macro integration, and Clippy
checks passed. Canonical `make check` exited 0 on the exact source commit.
It covered the Rust workspace, 1,803 JavaScript and Lykn tests (104 steps),
and 491 documentation tests. Loopback was available for
the existing plugin permission test. The generated output, esbuild
metafiles, independent and coordinator fixture sources and runtime
logs are preserved in the local scratch runs. The coordinator run is
`/private/tmp/lykn-s13-public-cases.dDJfkyIH`.

This checkpoint changes public case emission on the private native
route. Host captures, TDZ compatibility, paired Book work and promotion
remain separate. No Python.

The independent source and runtime verdict is in
`/private/tmp/lykn-s13-bundle-removal.WLcGfYYX/sol/public-case-checkpoint/independent-final-result.md`.
It includes 16 real final esbuild builds and a separate dead fielded
owner control. The independent live fixture recorded 12 true identity
and descriptor checks and the original payload and factory arity.
The pre-existing minifier function-name difference reproduced equally
on the baseline and the candidate.
