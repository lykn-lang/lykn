# Slice 13 host-support proof

2026-12-18. First proof under the [approved assignment](../cc-prompt.md).
The gate for unconditional removal under protected-host v2 is adverse.
Compiler-owned provenance establishes who authored an initializer. Under
the current host contract, it does not establish the identity or effects
of all runtime values that the initializer calls. No compiler edits or
purity markers were made.

## Frozen inputs

- Compiler `89b1ad72f16d4d7a0e18a15e3bc55c9924ff862b`,
  release binary SHA-256
  `925f55c90433ab7967df8be4c8521ee173029868a98ac41b52cfde4646b1d1e9`.
- Maintained Public and kernel writer came from the exact release workspace.
  The real CLI-built browser IIFE hash is
  `5df8c211bc0deb703d7259116f0e246a67490d8621637b5162aa147c60714dac`.
  Its `lykn.compile` ran in Deno and its emitted ESM was imported.
- Deno 2.9.6 on macOS arm64 for module execution, and esbuild 0.27.4 for
  a bounded unmodified application-bundling comparison. Each condition
  had a fresh Deno process. No Python or Node.

## What the unrequested-slot control showed

With standard intrinsics, all three modules logged `start-import`,
`source-evaluated`, and `import-result alive`.

| Same compiled input, observed host | Native, Public, exact browser IIFE and native kernel JSON writer |
| --- | --- |
| Ordinary alias captures with throwing `Array.isArray` getter | `start-import`, `source-evaluated`, `import-result alive` |
| Local `Object` shadow with the same getter | `start-import`, `eager Array.isArray`, `caught-same-error` |
| Local `Object` shadow without an ADT, same getter | `start-import`, `source-evaluated`, `import-result alive` |

The observer installs a real accessor just before dynamic import and
restores the property in `finally`. The accessor throws a unique
error, and the catcher checks identity. It does not substitute a compiler,
optimizer, module loader, or provider. Each shadowed producer actually
imports `objectFreeze` and `objectDefineProperties` from the fixed
`data:` module. That module evaluates all nine captures, including
`Array.isArray`, even though this producer requests only the two
`Object` operations from it. The unexpected read precedes the first
producer statement. The direct Source write control was rejected with
`host-contract v2: write to protected slot Array.isArray`. That check
does not preclude a host supplied by another module.

The unmodified esbuild baseline inlined the data module and removed its
unrequested `Array.isArray` read. The bundled shadowed module therefore
loaded and logged its source effect even under the throwing observer.
The bundle still reads the selected `Object` operations and constructs
the owner. That is behavior of esbuild 0.27.4, while the unbundled
module still performed the eager read. Independent Sol review
reproduced both stock and throwing traces in fresh restricted
Deno processes. The bundle retained unrelated `Symbol.for` and
`Number.isNaN` captures. Both artifacts still export the ADT.
This is a single-layout control. The frozen Arc06 comparison
retains its existing gate.

## Selected calls and shared live support

A second Lykn-authored observer installed getters for `Object.freeze`
and `Object.defineProperties` in a fresh Deno process. The returned
functions logged each call and forwarded it to the real builtin.
After removing the observer’s own trace lines, each module’s output
matched the corresponding stock run. The no-owner control had no
host events. The shadowed producer read and called both selected
operations before `source-evaluated`.

Across native checked, Public Source, actual browser-IIFE expansion,
and the maintained native-JSON writer, the six stock and instrumented
traces matched the native traces exactly.

The two-owner module made four `defineProperties` calls before
`argument-effect`, for case and namespace initialization, and one
after it, for the retained fielded factory. The same captured slot
served both jobs. This rules out deleting the shared alias with the
unused owner and rules out claiming the eager calls are unobservable
under v2.

Reproduce with the [two-owner source](host-support-fixtures/used-factory.lykn)
and [selected-slot observer](host-support-fixtures/observe-selected-slots.lykn).
Compile both with the pinned CLI and run the observer with the emitted
module path and `stock` or `observe`. Use the same observer on the
shadow and no-owner modules. Its `finally` restores both descriptors.

Sol independently recompiled the Lykn-authored selected-slot observer
with the exact release binary and matched its JavaScript bytes. Fresh
native and actual-IIFE runs reproduced the entire ordered trace.
An independent shadow replay also reproduced the two selected
captures and the calls before source evaluation.

An initial contributor observer was handwritten JavaScript. Its
results are excluded from acceptance. The probes linked here were
authored in Lykn, compiled by the actual release binary, and
executed with Deno.

## What this means for the approved design

The current release checks statically identifiable writes and preserves
lexical hygiene. It does not establish a pristine realm. An opaque
producer token can authenticate the declaration and exact generated
expression, but cannot authenticate whatever function or getter the
runtime supplied at a protected slot. Both local alias captures and
fixed data-module support run eagerly. Retain all unproved reads,
calls, imports and their observable timing under the current contract.
A hint on an enclosing IIFE or a narrower data import would require
proof for the operations it changes or a different explicit contract.

The smallest conservative follow-on would carry private provenance while
retaining unproved operations. That would leave TI-02 and LC-06 open.
If the goal remains actual elimination, approve a separate design
checkpoint for a build-time premise or host mechanism that establishes
the exact intrinsics at the time of their use. A stock-realm result is a
control, not evidence that this guarantee already exists. The 90 KiB
compiler cap, portable JSON boundary, S11/S12 ABI and Arc06 selection
remain at their recorded scope.

## Reproduce the unrequested slot control

Use the exact
[alias producer](host-support-fixtures/alias.lykn),
[shadow producer](host-support-fixtures/shadow.lykn),
[no-owner producer](host-support-fixtures/no-owner.lykn), and
[observer](host-support-fixtures/observe-untouched-slot.lykn) in a
scratch directory. Compile each to the corresponding `.mjs` with
the pinned CLI. For each producer run the observer in Deno with
permission to read only that scratch directory. Supply the compiled
relative module path followed by `stock` or `throwing`.
Compile the [direct-write negative](host-support-fixtures/protected-write.lykn)
and check the diagnostic above.

For the other writer routes emit native kernel JSON with
`lykn compile --kernel-json` and compile the
[route driver](host-support-fixtures/compile-other-routes.lykn).
Run its compiled module using the promoted workspace configuration
and supply the producer basename and the real built IIFE path.
The driver reads native JSON, invokes the maintained writer and
emits executable files for both Source paths. Re-run the observer
on each of its three outputs. On this pin all 18 supplementary
observations matched the six native observations exactly.

Compile the [bundling control](host-support-fixtures/bundle-controls.lykn)
and execute it with esbuild pinned by the promoted workspace configuration
and frozen lock. Use the same observer on the three bundles. Preserve
the raw ESM control alongside the bundled output when making a claim
about effects.

The scratch receipts for this run are under
`/private/tmp/lykn-s13-host-proof.Qz3DsLZf/eager-import-control`.
The observer initially required Deno's narrowly scoped dynamic-import
read permission. All quoted outcomes come from the subsequent real runs.

## Paired Lykn Book checkpoint

Book branch `codex/s13-adt-initialization-book` is at
`6f62fa6fa2abd83c4192a1c37d831aa9a27f48c3`, off the published
`56ccd982b6496b936205dbc4351da780d147253c` main. Chapter 33 §4
distinguishes activated nominal emission from legacy flat constructors
and adds the two-module `Spare` and `Outcome` lesson. Chapter 16 §6
links to that chapter page. A prior fragment link pointed at an
identifier removed by the EPUB renderer. The final page-level link
resolves within both HTML and EPUB. The lesson specifies a real Lykn
workspace and the rendered command matches the tested invocation.

Luna ran `make test-build`, seven targeted Lykn fences, the exact
compiled producer and consumer, and configured HTML and EPUB.
Sol independently extracted the exact text, made a real scratch Lykn
project with `lykn new`, and compiled and ran both modules. The output
was `module-effect`, `argument-effect`, and `consumer-result`.
Both emitted JavaScript files matched the files used by the pinned
esbuild 0.27.4 replay. The real bundled consumer kept that trace and
retained the unused `Spare` construction. The final EPUB archive
passed ZIP integrity, and the target chapter exists inside it.
This verifies the current-release lesson while the Slice 13
implementation and full TI-05 gate remain open.
