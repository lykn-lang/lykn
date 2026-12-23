# Resolved closure · private compiler boundary

Both compilers receive a complete ordered set of authoritative source
units and a current module ID. The caller is responsible for resolving
the actual installation. This private compiler does no I/O. A source
unit is identified by the same exact module ID as in its build options.
Each input carries its source, normalized mode and profile, and explicit
edges with literal specifier and resolved target ID. A pure barrel has
no selected owner. Its options describe its own compilation. Selection
on the defining unit alone determines each forwarded ABI.

## Private shape

Public uses the instance methods `buildClosure({currentModuleId, units})`
and `verifyClosure(receipt, {currentModuleId, units, products})`. Each unit
contains `moduleId`, `source`, `options` (same as build, with matching ID)
and `imports`. An edge has `specifier` and `targetModuleId`. Each product
contains `moduleId`, `javascript` and `typeInterfaces` describing its
reachable closure. The root product therefore covers every dependency.
Return products with an opaque receipt. Native uses equivalent typed
records including declarations. Check all products on reuse. The
ordering of a sequence of units may be retained as a build input.
Do not rely on mutable host data after successful verification.

A dedicated pure forwarding unit uses ordinary named import and
export syntax. This is a private extension of the build route.

```lisp
(import "./a.js" ((alias Receipt Bill)))
(exports Bill)
```

Emit the namespace and companion token and case bindings as live
reexports using the actual immediate boundary. Derive the local
physical names for Bill via existing naming rules. Resolve owner
identity to Receipt in A. Use the original token even through multiple
hops. Emit an actual static dependency for every unused edge. A file
can import two distinct names that ultimately represent the same
definition. Reject conflicting locals, missing or private exports,
duplicate logical IDs, unrepresented edges, foreign receipts, detached
units, ungrounded cycles, executable producers and unsupported paths.
No computed exports or global installation search. Preserve direct
producer diagnostics. Provide the module and failing input for errors.

## Supported edge subset

For this private trial accept relative ./ and ../ literals ending in
.js or .mjs before an optional query or fragment. Reject backslashes,
control characters, and empty named import lists. The host supplies
the actual target rather than a compiler guess. Validate the source's
edge set and every referenced export even for unused named imports.
A grounded cyclic import graph is valid when the requested binding
chain has one definition. Reject loops without a defining owner.
Normalize emitted export names only across the boundary. An alias
inside the source unit still needs exact spelling.

## Replay

Under the lead scratch directory, use routing/bill.lykn and
routing/catalog.lykn with receipt.lykn installed at a.js and b.js.
Use a.js?copy=1 and a.js#copy as additional distinct modules.
The path through bill and the direct path share one evaluated
owner. The other three paths must each have distinct tokens. Run
routing/use.lykn as a separate consumer. Also inspect physical tokens
and case exports, strict TypeScript declarations and all negative
controls from the [assignment](pv03-prompt.md).
