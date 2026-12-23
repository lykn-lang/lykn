# What a producer build certifies

The implementation and reviewer use `lang/.worktrees/p03-a17-m1` on
`codex/p03-a17-m1`, based on published `9829360d`. Reuse the
[compatibility matrix](../slice01-interface-contract-and-entry/artifacts/compatibility.md).
The build runs in the compiler process. An issuer object lives for
a single compiler instance. A fresh build under any other compiler
or revision necessarily has a different identity. There is no trusted
file format for receipts and no persistent receipt cache.

## PV-01

A producer supplies strict source for direct types and explicit
`(exports (type X))` forms. Check these before expansion. Reject
executable forms, macros, undeclared inputs and unsupported options.
No import, filesystem or host execution is needed in this first unit.
The issuer records the exact module identity, source text, assertion
mode, selected owner and profile. Resolve types, activate private
dependencies and describe declarations and actual exports. Pass the
description through S02. Issue a receipt only for a complete successful
build and require the original issuer for verification.

Native binds emitted JS and declarations for checked and stripped builds.
Public binds actual checked JS. Its compiler has no declaration or
stripped emitter, so reject those requests. Both bind the graph,
including per-owner profile, original identity and physical exports.
A receipt from a different instance, copied metadata alone, or any
changed input or product cannot verify. The receiver can rebuild.
No module code runs to discover its properties.

Use a singleton-only example for identical output across assertion
modes. Verify mutation of an outer field and shared nested referent
separately. Exercise a private type in a public payload and require a
real nominal guard when checked. Keep the historical no-graph path.

## PV-02 and PV-03

The next unit applies this same process to generic heads and full
positional field applications. Retain the compiler's scoped binder
identity. The type parameter disappears at runtime. A fieldless case
is still one shared singleton. TS declarations must narrow the right
variant, preserve writable versus readonly fields, type applied arguments
and keep private names internal. Do not imply a checked payload type
from a frozen outer object.

A graph adapter must start with authoritative resolved inputs. It checks
every static edge, including unused dependencies. Keep exact identity
through forwarding, query and fragment. Validate any dependency's
own evidence before using it and recheck it on reuse. Require one
original binding through aliases and separate distinct installations.
The adapter must fail before evaluating any producer when facts are
missing, stale, incompatible or ambiguous. Imported pattern lowering
and standard package activation are subsequent work.
