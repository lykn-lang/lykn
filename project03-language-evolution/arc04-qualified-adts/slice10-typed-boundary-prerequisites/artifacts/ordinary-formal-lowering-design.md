# Ordinary formal-parameter lowering design

TB-02 needs to retain the selected value from an object pattern and
keep its guard at entry to the user's body. The active target is
synchronous single-clause `func` and `fn`, with a selected object
path that can use the published one-property projection operation.
Generator and iterator-crossing setup require separate proof.

## Actual scope seam

Native emits kernel after source macro expansion. It builds
`emitter/runtime_names.rs::NamePlan` over that kernel before physical
name rewriting and host-reference materialization. The plan already
records separate parameter and body var bindings and couples implicit
copies to the same physical name. Delivery 03 corrects the condition
that makes those regions distinct for nested formal defaults.

Public Source builds an initial kernel callable in
`packages/lang/classifier.js`. The child expansion in
`packages/lang/expander-core.js` may introduce body declarations, so
that first construction is too early to finalize body collisions.
The whole and fragment paths pass expanded kernel to
`transportSourceBindings`, which uses `projectWriterBindings` and
the actual writer's parameter, lexical and body-var roles. This
transport is live. Extending it to expose just the relevant callable
facts avoids building a second source-binding resolver.
The [expanded binding witness](nested-default-binding-prerequisite.md#connection-to-ordinary-projection)
uses the public report to identify an actual body var copy while
excluding a separate live parameter.

Supply the lowering with the original callable occurrence and its
expanded kernel, the typed selector plan, and the exact body
declaration relationships. Keep the type annotation, external
selector key, captured value, and leaf binding occurrence distinct.
Carry callable metadata by owned occurrence identity or a private
annotation through the relevant existing pass. A span or the printed
identifier can repeat after macro expansion. Preserve the original
bindings through physical-name assignment and retain the normal
reserved-name and opaque-interoperability diagnostics.

## Lowering and discriminators

1. Give the original callable private incoming slots, with its
   original arity cutoff and original rest slot. A nested binding
   default does not set the callable's arity. An original top-level
   formal default needs the equivalent cutoff in the raw signature.
   Use compiler-owned undefined for a placeholder and retain
   non-simple argument mapping where necessary. Keep the outer
   callable kind, receiver, argument object and constructability.
2. Initialize all source parameters in order in one mutable lexical
   region. Use JS binding defaults so later defaults see earlier
   initialized values, forward references have TDZ, and an anonymous
   default initialized by a binding receives its inferred name. An
   own-field binding carrier can feed a raw scalar into a native
   binding default. For affected object paths, reuse ordered
   one-property selection and capture. Keep unaffected iterator
   subtrees as native binding patterns.
3. Keep the original guard, precondition and body execution in a
   distinct body environment. A synchronous lexical arrow can
   preserve the receiver, arguments and new.target across this step.
   Transfer an initialized value into a separate body binding only
   for a supported original var redeclaration of that parameter.
   A default closure and a body mutation to a non-redeclared
   binding must still share the same live value. Preserve original
   function-hoist precedence and lexical duplicate diagnostics.
   Require evidence before enabling shapes for which the current
   binding report cannot establish those relationships.
4. Check the captured projected value at the existing guard point.
   Preserve sibling getter/default order, descendant checks, foreign
   exceptions and actual return/pre/post behavior. Keep assertion
   stripping on its original parameter path while it is equivalent
   to the checked emission with its guards removed. Include native,
   public, browser and cold embedded paths in the production proof.

The [first proof](formal-parameter-proof.md) discriminates a shared
body var environment from a separate one. The
[live-binding replay](ordinary-live-binding-replay.tar.gz) checks
another property of the latter. Both the native and public routes
retain the receiver, original rest, `arguments.length`, arity,
new.target and the constructed object's prototype when an ordinary
body calls the staged closure. A default closure observes the body
mutation from `Ada` to `Ada!`. The independent negative control
copies that same non-redeclared leaf into the inner body parameters.
It observes stale `Ada` in both compilers. The report and raw exits
are in the packet, SHA-256
`6f9c8bf6476f5c8f4a47f4a9b01bf7a4c71856c0b56b1521ab2838b2fa33f96f`.
Replay with the release compiler pinned by commit and binary digest
in the packet's report. These are kernel shape tests. They
guide implementation and do not close any production projection row.
