# M1 compatibility matrix · frozen before implementation

This is the [decision](v2-interface-decision.md) expressed as executable
obligations. Rows are requirements. Passing a present-day baseline does
not establish any future reader, writer or managed selection behavior.

| Required producer and wire | Managed v1 reader or writer | V2 reader | V2 writer |
| --- | --- | --- | --- |
| Exact v1, mutable v1 ABI | Read unchanged or write v1 after LI-01 | Validate then lift. No generics or proof appear | Preserve a v1 record on a lossless legacy target or emit an explicit v2 graph with unchanged producer |
| Wire v2 with only mutable owners | Reject required wire v2 before any effect | Validate all signatures even if owner ABI is old | Wire v2, explicit mutable profile. Never silently strip type arguments |
| Wire v2 including a frozen owner | Reject before any effect | Require exact frozen descriptor, actual v2 bindings and matching build | Emit exact v2 descriptor only for an actually selected frozen producer |
| Mixed graph and renamed barrel | Reject if any required edge needs wire v2 | Preserve each original owner, profile, owner arguments and actual boundary aliases | Rebase references to resolved instances. Never mint replacement brands |
| Unsupported or inconsistent required record | Reject | Reject without downgrade | Reject or rebuild from trusted current source before issuing output |
| Unselected optional dependency | Exclude only outside actual graph | Same | Same |

A historical consumer without a reader is an additional control. Calling
it directly can ignore unknown options. The managed adapter must refuse
unsupported clients before loading any producer, even one imported only
for its effects. No guarantee is attached to unmanaged JS. Use a visible
producer effect to distinguish selection failure from failure after
evaluation. Recheck old-client behavior in M3.

## Falsifiers

| ID | Working witness | Change exactly one fact | Required observation |
| --- | --- | --- | --- |
| V01 | Renamed type and two aliases through one loader | Resolve a second installation, query or fragment | First aliases share static owner and runtime token. Cross-owner match rejects or falls through as appropriate. A fresh evaluation has its own token |
| V02 | Reachable private payload reference | Remove definition, expose private owner, duplicate logical ID or normalized name | Reject deterministically with owning module and path |
| V03 | Scoped positional parameters in nested owner and callback | Free or repeated binder, wrong owner arity, exchanged arguments of distinct types, illegal void, irregular recursion | Reject malformed graph or the incompatible use. Valid permutation changes its meaning |
| V04 | Valid profile at each definition | Change ABI alone, duplicate capability, change export target, invent v1 alias | Reject even on unused required imports. No producer action |
| V05 | Trusted exact build and graph | Change one dependency, input, revision, mode, byte, declaration or binding | Rebuild or diagnose. Replacing only an adjacent hash must still fail |
| V06 | Public callable reexport reaches its definition | Add an ungrounded cycle, wrong export, private reference leak or ambiguous path | Reject. A declaration-only JS helper cannot establish match coverage |
| V07 | Frozen outer case with an aliased payload | Change outer property versus nested referent | Real outer change fails, nested alias remains live. Compare actual descriptors and frozen singleton to v1 |
| V08 | Local compilation without metadata | Supply mismatched current ID, extra keys, malformed record or unsupported version | Keep the local control. A typed request must fail in both assertion modes and Public/browser strict |
| V09 | Strict TS narrows a declared case via a barrel | Mix equal names from different installations, write a readonly field, use an absent field | Reject the incompatible consumers while retaining writable v1 payloads |

Hold source and generated products together. Run native check, checked
and stripped compilation, Public and browser ESM, classic where supported,
fresh build and dist, real JS and strict TypeScript. Compare exact field
effects, emitted bytes and loaded instances. Keep rejection diagnostics
and distinguish malformed options from failures of source use. Retain
all misses and unsupported routes. M2 owns helper evidence and M3 owns
the wider compatibility rehearsal.
