# L1 JavaScript compiler return

Implemented the declaration-only L1 stage in the Public/browser JavaScript
compiler. Strict modules containing a direct generic type declaration must
contain only direct type declarations. Generic definitions are validated and
erased; monomorphic co-declarations continue through the existing emitter.

The private graph records nominal owner objects, ordered binder slots, field
references to builtins/owners/slots, and nested applications. Validation covers
normalized owner/case/field collisions, duplicate and invalid binders, unknown
or bare generic fields, application kind/arity, regular self recursion, and
inter-owner cycles. Legacy non-strict, nested, and macro-produced generic heads
remain outside the new stage and fail closed through the existing type-head
diagnostic. Existing legacy unknown annotations in monomorphic declarations
remain accepted.

Changed files:

- `packages/lang/expander-core.js`
- `packages/lang/surface-type-context.js` (exports read-only membership
  predicates; existing lexical-name behavior is unchanged)
- Matching embedded copies under
  `crates/lykn-lang/embedded/packages/lang/`
- `test/forms/parametric-type-declarations.test.js`

Verification on the assigned worktree:

- `lykn build` passed.
- `lykn test test/forms/parametric-type-declarations.test.js` passed: 11/11.
- `make bundle-size-check` passed: 92,144 gzip bytes, 16 bytes under the
  92,160-byte limit.
- Package/embedded copies compare byte-for-byte, and `git diff --check` passed
  for the owned files.

The L1 stage does not emit generic constructors or nominal runtime bindings.
It does not infer constructor instances, check generic payloads, or lower
applications in monomorphic fields; those remain outside this slice.
