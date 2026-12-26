# Callable evidence required by Project21

Incoming work from [Arc02 S01](../../project21-functional-composition/arc02-generalised-composition/slice01-context-and-dispatch/closing-report.md)
on 692c6bdd. See the [register](../../backlog/discoveries.md).
These are acceptance inputs. No change in release ownership or publication.
Extract the [packet](../../project21-functional-composition/arc02-generalised-composition/slice01-context-and-dispatch/artifacts/control.tar.gz).
Relative fixture names below start at `p21-lead/export/target/p21-lead`.
Use each family's `inputs/*.lykn`, `observations.json` and `outputs/`.
Keep the original observations unchanged when testing fixes.

1. **D-2612-KFWD**. Isolate the Public proof loss with
   `edge/scalar-forward` before touching ADT logic. A saved unary function
   calls `(relay (start x) finish)`. Native returns 6. Public and browser
   lose the signature of the second argument. Require 6 everywhere,
   then `edge/chain-direct` must agree with `edge/chain-relay`. Verify
   `edge/wrong-stage` rejects the actual mismatch once the body checks.
   Check stable lexical captures separately from reassignable values.
   Never reorder calls or preserve proof across a real possible mutation.
2. **D-2612-KMCB**. Compare `contract/named` with `contract/three`.
   The direct generic argument needs a concrete callback instance that
   contains another function type. Require equivalent safe specialization
   or an explicit common restriction. Keep conflicting owner, payload,
   error and output checks, and reject unresolved escapes.
3. **D-2612-KLEX**. Compare `selection/lexical`,
   `selection/lexical-control` and `contract/selected-bind`.
   Preserve applied result evidence through an immutable local alias if
   the call is proved. Require shadowing, rebinding, wrong family and
   wrong payload controls on both backends. Decide the result of the
   whole let independently of any operator lowering.
4. **D-2612-KIMP**. With `fixed/provider.lykn` compiled to
   `fixed/provider.js`, compare named and inline stages, ordinary and
   operator aliases, a typed output and a module with actual interface
   evidence. Raw JS imports alone cannot establish a typed return. Specify
   safe boundary behaviour and check parity without inferring a signature
   from the name or declaration-shaped JS. The rejected generic export
   in `library/compile.log` is a separate current language limit.
5. **D-2612-KSHF**. Preserve unsigned shift and shift assignment. Design
   only after the [lexical opt-in decision](../../project21-functional-composition/arc02-generalised-composition/slice01-context-and-dispatch/artifacts/selection.md).
   Then establish local owner evidence before encoding a module contract.
   Include a third owner, imported consumers, negative controls and cost.
   Never infer an instance from the mere availability of a function name.

The first three can be addressed separately from any dispatch decision.
Keep the established stable scalar capture boundary intact. Make a new
design case if expanding it becomes necessary.

The `identity` pair is a distinct question for Project11. If it requires
wrapper identity, investigate whether the proven immutable Err arm can
preserve an unchanged E across a change in the unused success parameter.
Reject this transfer for Ok and changed E. Do not globally relax invariance.
