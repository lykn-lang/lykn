# Public/browser L2 construction and C3 callable handoff

## Files

- `compiler/packages/lang/expander-core.js`
- Byte-identical embedded copy: `compiler/crates/lykn-lang/embedded/packages/lang/expander-core.js`
- Focused tests: `compiler/test/forms/parametric-type-{construction,callable,declarations}.test.js`

## Verification

From `compiler/`:

```sh
/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/gate/bin/lykn build
/private/tmp/lykn-p03-a10.ibqxv6jL/repair/arbiter/target/tools/deno test --config project.json -A test/forms/parametric-type-callable.test.js test/forms/parametric-type-construction.test.js test/forms/parametric-type-declarations.test.js
```

Focused Deno result: 23/23 passed. The independent Public replay reported 64 inputs × 2 routes with zero failures. Browser bundle: 95,848 gzip bytes, 2,456 bytes below the 98,304-byte cap. Embedded/public `expander-core.js` copies compare byte-for-byte; `git diff --check` passed.

## Accepted public behavior in this checkpoint

- Direct local generic ADT construction with literal primitive facts and ordered applied typed-bind context. Existing nominal owner/case runtime identity is preserved; arguments are erased.
- C2 nested and recursive substitution, immutable source-order binding facts, exact normal-branch joins, literal `true`/`false` pruning, and conservative evidence invalidation after mutation or opaque calls.
- C3 synchronous named single-clause local functions with fixed simple positional applied parameters and applied returns. Bodies are checked before annotation erasure, and direct local calls check applied arguments. Function-call results do not create static facts.
- `:void` is rejected at every depth inside applied generic arguments, including callable formal/return applications; the existing ordinary `:returns :void` surface remains accepted.

The checker rejects unresolved slots, mismatched or unproved payloads, bare generic owner/constructor values (including when nested under explicit `:any`), dynamic constructor access, generic type/callable exports, callable aliases, shadowed or unsupported callable uses, and callable return bodies crossing mutation or opaque calls. Macro invocation in a generic-owner module fails closed. Existing ordinary branches with differing primitive types remain outside generic inference.

Patterns, imported/exported callable proofs, arbitrary callable shapes, callable-result inference, foreign or mutable generic flow beyond the conservative invalidation barrier, and general effect analysis remain outside this checkpoint.
