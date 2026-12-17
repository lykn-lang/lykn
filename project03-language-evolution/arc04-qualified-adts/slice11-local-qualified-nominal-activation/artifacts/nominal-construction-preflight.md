# Next construction checkpoint — actual host and writer prerequisites

This preflight supports the Slice 11 nominal implementation after direct
call validation. The [accepted S01 runtime contract](../../slice01-contract-and-emission-design/artifacts/qualified-adt-contract.md)
governs the behavior. This record makes no new bundle layout or ABI choice.

## Existing compiler machinery

- Native `crates/lykn-lang/src/emitter/forms.rs::emit_type` only
  receives constructors and returns flat per-case declarations.
  `packages/lang/classifier.js::emitTypeMacro` similarly emits
  flat cases after recording an owner in the private Source context.
  An eventual namespace must be built from the owning declaration
  at its actual initialization point. Keep the outgoing namespace
  read and call in Source order so aliases in TDZ still suppress
  argument effects.
- The pinned compiler has the later host-contract v2 implementation.
  Native `ast/sexpr.rs::HostReference` and public
  `surface-helpers.js::hostReference` already carry compiler-owned
  references for `Symbol`, `Symbol.for`, `Object.freeze` and
  `Object.defineProperties`, along with existing guard/error roots.
  The actual finalizers lower those references through the kernel/JS
  writer path. This is the mechanism to exercise instead of emitting
  a user-visible free `Symbol` or relying on name spelling alone.
- The checked/stripped rest-formal preparation in those same emitters
  already constructs literal null-prototype descriptor tables and
  records, listing value, writable, enumerable and configurable.
  Reuse the underlying construction and writer conventions. The
  payload `__proto__` is an owned data property; handle its key
  without treating it as an object-prototype initializer.

## First runtime oracle and current result

The [private-owner construction witness](witnesses/d04-private-owner-construction.lykn)
uses two same-spelled fielded cases under different local owners,
one zero-field case through an immutable alias, and an owned
`__proto__` payload. It also exercises a valid detached call with
an extra argument. Its expected eventual stdout is:

```text
namespace-frozen true
singleton true true
fresh-fielded true true
different-owner true
tag Text false true false
brand symbol false false false
payload hello true true true
prototype-data 7 true true
mutable-payload edited
```

On compiler `c8a04caa` in the managed Slice 11 source worktree, real
native `lykn check` rejects the distinct `Author:Text` at 2:14 as a
flat duplicate of `Label:Text`. Public and browser compilation exit
successfully. Executing both emitted modules with Deno 2.9.6 instead
fails during JavaScript parsing at the second emitted `function Text`.
This makes the flattening gap observable independently of future
guard and match behavior. A complete source candidate also needs
separate host-root shadow, inherited descriptor pollution, same-source
loader instance, TDZ and stripped controls specified by the slice plan.
The eventual public namespace and exact inline export ABI remain
subject to S12 composition.
