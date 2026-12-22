# Native proof across an opaque callback on a frozen wrapper

This is a separate native follow-up to the Public/browser repair. The
[witness](witnesses/native-frozen-opaque-child.lykn) declares a
`Crate<number>` whose field is an `Option<number>`. It selects
`frozen-outer-v2` only for `Crate`, so the child is writable. The first
guard changes the child's payload to a string and returns false. The
following arm passes the child to a local `Option<number>` formal.

At promoted native compiler `36da0b14`, ordinary native check rejects.
The frozen `Crate` profile accepts native check and both emission
modes. Checked output reaches the number return assertion and throws.
Stripped output prints `changed`. Coordinator and CDC reproduced the
frozen result using the same promoted native CLI. The repaired
Public/browser routes reject the concrete argument in both profiles.

The likely seam for native is
`is_stable_frozen_primitive_instance` in
`crates/lykn-lang/src/analysis/parametric_construction.rs`. Looking at
the applied type arguments alone can treat the wrapper as scalar
because its argument is `number`. The declared field applies
`Option` to that argument. Check the instantiated field shape and
resident value proof before deciding which facts the opaque effect
can invalidate. Keep the selected frozen own-scalar control and the
captured primitive control in the same verification.

This native correction remains open. The reconstruction change
scoped in this slice supplies only number evidence to a fresh
constructor's successful branch.
